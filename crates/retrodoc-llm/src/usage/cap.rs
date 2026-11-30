//! The token cap of a command (`specs/token-cap.md`): a call goes out only when the tokens the
//! command used, plus a reserve per call in flight and one for itself, stay within the cap. The
//! reserve is the most tokens one answered call of the command used; until a call has answered
//! with tokens there is no reserve to go by, so the calls go out one at a time. A call past the
//! cap waits for the calls in flight, whose reserves are only bounds, and is refused once none is
//! left: no call is ever dropped in flight. The tokens are those the servers reported (ADR 0015):
//! under a cap, an answer without usage stops the command, and every call after it is refused.

use super::{Usage, UsageTracker};
use crate::LlmError;

/// The admission state of a capped command.
#[derive(Debug)]
pub(super) struct Gate {
    cap: u64,
    /// Calls admitted and not yet ended.
    in_flight: u64,
    /// The most tokens one answered call used; none before the first answer with tokens.
    largest: Option<u64>,
    /// The model of the first answer without usage: the cap cannot hold from then on.
    no_usage: Option<String>,
    /// The pass the first refused call was made in.
    refused_in: Option<String>,
}

/// Whether a call can go out now.
enum Admission {
    Go,
    /// Calls are in flight: no call has answered with tokens yet, or the reserves of those in
    /// flight leave no room. Wait for one to end.
    Wait,
    Refuse,
}

impl Gate {
    pub(super) fn new(cap: u64) -> Self {
        Self {
            cap,
            in_flight: 0,
            largest: None,
            no_usage: None,
            refused_in: None,
        }
    }

    pub(super) fn cap(&self) -> u64 {
        self.cap
    }

    fn admit(&mut self, used: u64) -> Admission {
        let admission = match self.largest {
            None if self.in_flight > 0 => Admission::Wait,
            None => Admission::Go,
            Some(largest) => {
                let reserved = (self.in_flight + 1).saturating_mul(largest);
                if used.saturating_add(reserved) <= self.cap {
                    Admission::Go
                } else if self.in_flight > 0 {
                    Admission::Wait
                } else {
                    Admission::Refuse
                }
            }
        };
        if matches!(admission, Admission::Go) {
            self.in_flight += 1;
        }
        admission
    }

    /// Takes the tokens of a call `model` answered into the reserve; an answer of zero tokens gives
    /// none, and one without usage closes the gate.
    pub(super) fn answered(&mut self, model: &str, usage: Option<Usage>) {
        let Some(usage) = usage else {
            self.no_usage.get_or_insert_with(|| model.to_string());
            return;
        };
        let tokens = usage.prompt_tokens + usage.completion_tokens;
        if tokens > 0 {
            self.largest = Some(self.largest.map_or(tokens, |largest| largest.max(tokens)));
        }
    }

    fn release(&mut self) {
        self.in_flight = self.in_flight.saturating_sub(1);
    }
}

/// A call admitted under the cap; ending it (drop) frees its reserve and wakes the calls waiting
/// for a first answer.
pub(super) struct Admitted {
    tracker: Option<UsageTracker>,
}

impl Drop for Admitted {
    fn drop(&mut self) {
        if let Some(tracker) = self.tracker.take() {
            if let Some(gate) = tracker.lock().gate.as_mut() {
                gate.release();
            }
            tracker.ended.notify_waiters();
        }
    }
}

impl UsageTracker {
    /// Caps the tokens of the command at `cap` (`specs/token-cap.md`).
    pub fn set_cap(&self, cap: u64) {
        self.lock().gate = Some(Gate::new(cap));
    }

    /// The pass the cap first refused a call in, if it refused one.
    #[must_use]
    pub fn refused_pass(&self) -> Option<String> {
        self.lock().gate.as_ref()?.refused_in.clone()
    }

    /// The cap of the command, if any.
    #[must_use]
    pub fn cap(&self) -> Option<u64> {
        self.lock().gate.as_ref().map(Gate::cap)
    }

    /// Waits until a call can go out under the cap, or refuses it when it would pass the cap with no
    /// call in flight, or once a server answered without usage.
    pub(super) async fn admit(&self) -> Result<Admitted, LlmError> {
        loop {
            // Made before reading the state, so an end in between still wakes it.
            let ended = self.ended.notified();
            {
                let mut inner = self.lock();
                let used = inner.used();
                let pass = inner.current_pass();
                let Some(gate) = inner.gate.as_mut() else {
                    return Ok(Admitted { tracker: None });
                };
                if let Some(model) = &gate.no_usage {
                    return Err(LlmError::NoUsageUnderCap {
                        model: model.clone(),
                    });
                }
                match gate.admit(used) {
                    Admission::Go => {
                        return Ok(Admitted {
                            tracker: Some(self.clone()),
                        })
                    }
                    Admission::Refuse => {
                        gate.refused_in.get_or_insert(pass);
                        return Err(LlmError::TokenCap {
                            used,
                            cap: gate.cap,
                        });
                    }
                    Admission::Wait => {}
                }
            }
            ended.await;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use async_trait::async_trait;
    use tokio::time::Instant;

    use super::super::UsageProvider;
    use crate::{CompletionRequest, CompletionResponse, LlmError, LlmProvider, UsageTracker};

    /// Answers after 10 ms with `prompt` and `completion` tokens (no usage when `silent`), and
    /// notes when each call started.
    struct Fake {
        prompt: u64,
        completion: u64,
        silent: bool,
        sent: AtomicU64,
        starts: Mutex<Vec<Duration>>,
        origin: Instant,
    }

    impl Fake {
        fn answering(prompt: u64, completion: u64) -> Self {
            Self {
                prompt,
                completion,
                silent: false,
                sent: AtomicU64::new(0),
                starts: Mutex::new(Vec::new()),
                origin: Instant::now(),
            }
        }
    }

    #[async_trait]
    impl LlmProvider for Fake {
        async fn complete(&self, _: CompletionRequest) -> Result<CompletionResponse, LlmError> {
            self.sent.fetch_add(1, Ordering::SeqCst);
            self.starts.lock().unwrap().push(self.origin.elapsed());
            tokio::time::sleep(Duration::from_millis(10)).await;
            Ok(CompletionResponse {
                content: "ok".to_string(),
                model: "m".to_string(),
                usage: (!self.silent).then_some(super::Usage {
                    prompt_tokens: self.prompt,
                    completion_tokens: self.completion,
                    cached_tokens: 0,
                }),
                ..Default::default()
            })
        }
    }

    fn request() -> CompletionRequest {
        CompletionRequest {
            messages: Vec::new(),
            model: None,
            json_schema: None,
            tools: Vec::new(),
        }
    }

    fn capped(cap: u64, fake: Fake) -> (UsageTracker, Arc<UsageProvider<Arc<Fake>>>, Arc<Fake>) {
        let tracker = UsageTracker::new();
        tracker.set_cap(cap);
        let fake = Arc::new(fake);
        let provider = Arc::new(UsageProvider::new(Arc::clone(&fake), tracker.clone()));
        (tracker, provider, fake)
    }

    // spec: CAP-2, CAP-6 (internal: the cap is the accounting's, proven with a fake provider and a paused clock)
    #[tokio::test(start_paused = true)]
    async fn a_call_that_would_pass_the_cap_is_refused_unsent() {
        let (tracker, provider, fake) = capped(10_000, Fake::answering(1_500, 500));

        for _ in 0..5 {
            provider.complete(request()).await.unwrap();
        }
        let refused = provider.complete(request()).await.unwrap_err();

        assert!(matches!(
            refused,
            LlmError::TokenCap {
                used: 10_000,
                cap: 10_000
            }
        ));
        assert!(refused.refuses_every_call());
        let message = refused.to_string();
        assert!(message.contains("token cap"), "{message}");
        assert!(message.contains("10000 tokens used"), "{message}");
        assert_eq!(fake.sent.load(Ordering::SeqCst), 5);
        assert_eq!(tracker.report().total().calls, 5);
        assert_eq!(tracker.cap(), Some(10_000));
    }

    // spec: CAP-6 (internal: calls in flight need a fake provider and a paused clock)
    #[tokio::test(start_paused = true)]
    async fn each_call_in_flight_holds_a_reserve_and_a_call_past_the_cap_waits_for_them() {
        let (_, provider, fake) = capped(10_000, Fake::answering(1_500, 500));
        for _ in 0..3 {
            provider.complete(request()).await.unwrap();
        }

        // 6000 used, 2000 the largest call: one in flight leaves room for one more, not two; the
        // third waits for them, then finds the cap reached with none in flight.
        let (a, b, c) = tokio::join!(
            provider.complete(request()),
            provider.complete(request()),
            provider.complete(request()),
        );

        assert!(a.is_ok() && b.is_ok());
        assert!(matches!(c, Err(LlmError::TokenCap { used: 10_000, .. })));
        assert_eq!(fake.sent.load(Ordering::SeqCst), 5);
        let starts = fake.starts.lock().unwrap().clone();
        assert_eq!(starts[3..], [Duration::from_millis(30); 2]);
    }

    // spec: CAP-6 (internal: calls in flight need a fake provider and a paused clock)
    #[tokio::test(start_paused = true)]
    async fn a_call_held_by_the_reserves_goes_out_once_the_calls_in_flight_used_less() {
        let tracker = UsageTracker::new();
        tracker.set_cap(10_000);
        let big = UsageProvider::new(Fake::answering(1_500, 500), tracker.clone());
        let small = Arc::new(Fake::answering(250, 250));
        let provider = UsageProvider::new(Arc::clone(&small), tracker.clone());
        for _ in 0..3 {
            big.complete(request()).await.unwrap();
        }

        // 6000 used, 2000 the largest call: the third small call waits for the first two, which
        // use 500 each, and then has room (7000 + 2000).
        let (a, b, c) = tokio::join!(
            provider.complete(request()),
            provider.complete(request()),
            provider.complete(request()),
        );

        assert!(a.is_ok() && b.is_ok() && c.is_ok(), "{c:?}");
        assert_eq!(small.sent.load(Ordering::SeqCst), 3);
        assert_eq!(tracker.report().total().prompt_tokens, 3 * 1_500 + 3 * 250);
    }

    // spec: CAP-6 (internal: calls in flight need a fake provider and a paused clock)
    #[tokio::test(start_paused = true)]
    async fn an_answer_of_zero_tokens_gives_no_reserve() {
        let (_, provider, fake) = capped(1_000_000, Fake::answering(0, 0));

        let (a, b, c) = tokio::join!(
            provider.complete(request()),
            provider.complete(request()),
            provider.complete(request()),
        );

        assert!(a.is_ok() && b.is_ok() && c.is_ok());
        let ms = Duration::from_millis;
        assert_eq!(*fake.starts.lock().unwrap(), [ms(0), ms(10), ms(20)]);
    }

    // spec: CAP-4 (internal: the pass a refusal falls in is read from the tracker)
    #[tokio::test(start_paused = true)]
    async fn the_tracker_keeps_the_pass_a_call_was_refused_in() {
        let (tracker, provider, _) = capped(2_000, Fake::answering(1_500, 500));
        tracker.set_pass("features");
        provider.complete(request()).await.unwrap();
        tracker.end_pass();
        assert_eq!(tracker.refused_pass(), None);

        tracker.set_pass("use-cases");
        provider.complete(request()).await.unwrap_err();

        assert_eq!(tracker.refused_pass().as_deref(), Some("use-cases"));
    }

    // spec: CAP-6 (internal: calls in flight need a fake provider and a paused clock)
    #[tokio::test(start_paused = true)]
    async fn until_a_call_answers_the_calls_go_out_one_at_a_time() {
        let (_, provider, fake) = capped(1_000_000, Fake::answering(10, 10));

        let (a, b, c) = tokio::join!(
            provider.complete(request()),
            provider.complete(request()),
            provider.complete(request()),
        );

        assert!(a.is_ok() && b.is_ok() && c.is_ok());
        let starts = fake.starts.lock().unwrap().clone();
        let ms = Duration::from_millis;
        assert_eq!(starts, [ms(0), ms(10), ms(10)]);
    }

    // spec: CAP-8 (internal: a server without usage is a fake provider)
    #[tokio::test(start_paused = true)]
    async fn under_a_cap_an_answer_without_usage_stops_the_command() {
        let silent = Fake {
            silent: true,
            ..Fake::answering(0, 0)
        };
        let (_, provider, fake) = capped(1_000, silent);

        let error = provider.complete(request()).await.unwrap_err();

        assert!(error.refuses_every_call());
        let message = error.to_string();
        assert!(message.contains("reports no token counts"), "{message}");
        assert!(message.contains("--token-cap"), "{message}");
        // Every next call is refused unsent: its answer would be thrown away.
        let again = provider.complete(request()).await.unwrap_err();
        assert!(matches!(again, LlmError::NoUsageUnderCap { .. }));
        assert_eq!(fake.sent.load(Ordering::SeqCst), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn without_a_cap_nothing_is_held() {
        let tracker = UsageTracker::new();
        let fake = Arc::new(Fake::answering(10, 10));
        let provider = UsageProvider::new(Arc::clone(&fake), tracker.clone());

        let (a, b) = tokio::join!(provider.complete(request()), provider.complete(request()));

        assert!(a.is_ok() && b.is_ok());
        assert_eq!(
            *fake.starts.lock().unwrap(),
            [Duration::ZERO, Duration::ZERO]
        );
        assert_eq!(tracker.cap(), None);
    }
}
