# Roadmap

The planned work of the project, grouped into milestones, in the order they are meant to land: the user orders them.
A milestone becomes issues once it is shaped (`skill:create-issue`); the `priority` and `depends_on` of each issue file order them within a milestone (`cardinal run next-issue`).
States: `idea`, `shaped`, `in issues`, `done`; `cardinal run release` adds `- Released: v<version>` to a `done` one
and moves it to [ROADMAP-done.md](ROADMAP-done.md). A milestone carries no date unless the project gives it one.

The released milestones are in [ROADMAP-done.md](ROADMAP-done.md); the ones up to "A large application, one bounded
context at a time" are the phases 1 to 11 of the former `PLAN.md`, in their order. The dated findings behind them are
in `docs/findings.md` and the closed issues in `issues/done/`.

## A local model, measured

- Goal: one complete benchmark run of an application on the local model, with its figures and duration next to the
  hosted baseline, or the principle of `PRODUCT.md` that a small local model is a valid target amended.
- Why: the only complete local attempt on linkding (2026-10-27) failed on the 120 s timeout; the loopback default is
  900 s since, and no local run has been made again.
- State: in issues
- Issues:
  - [complete_local_benchmark_run](issues/complete_local_benchmark_run.md)

## Read by someone taking an application over

- Goal: the generated docs of an application read by a person who takes it over (developer, product owner), with
  what they found right, wrong, missing and useless, written as dated findings.
- Why: the users of `PRODUCT.md` are assumed: only the author has read generated docs so far, and the benchmark
  measures likeness to a reference, not use.
- State: in issues
- Issues:
  - [read_by_someone_who_knows_the_application](issues/read_by_someone_who_knows_the_application.md)
  - [benchmark_on_an_application_the_user_knows](issues/done/benchmark_on_an_application_the_user_knows.md)
  - [hide_the_root_markdown_of_the_benchmark_baselines](issues/done/hide_the_root_markdown_of_the_benchmark_baselines.md)
  - [judge_no_pair_with_one_reference_left](issues/judge_no_pair_with_one_reference_left.md)
  - [repeat_the_narratives_rating_of_the_judge](issues/done/repeat_the_narratives_rating_of_the_judge.md)
  - [rate_again_a_flipped_batch_of_narratives](issues/done/rate_again_a_flipped_batch_of_narratives.md)
  - [one_form_to_review_and_edit_a_section](issues/done/one_form_to_review_and_edit_a_section.md)
  - [debt_lists_fixed_items_apart](issues/done/debt_lists_fixed_items_apart.md)
  - [human_edits_and_reviews_guide_the_next_run](issues/done/human_edits_and_reviews_guide_the_next_run.md)
  - [agent_helps_settle_a_disputed_section](issues/done/agent_helps_settle_a_disputed_section.md)
  - [keep_the_slugs_of_a_unit_asked_again](issues/done/keep_the_slugs_of_a_unit_asked_again.md)
  - [keep_the_outdated_mark_of_untouched_edited_fields](issues/done/keep_the_outdated_mark_of_untouched_edited_fields.md)
  - [estimate_counts_the_units_a_wrong_review_asks](issues/done/estimate_counts_the_units_a_wrong_review_asks.md)
  - [settling_proposal_in_the_readers_words](issues/done/settling_proposal_in_the_readers_words.md)
  - [settling_proposes_within_its_first_question](issues/done/settling_proposes_within_its_first_question.md)
  - [what_a_review_status_means_once_corrected](issues/done/what_a_review_status_means_once_corrected.md)
  - [settling_proposal_refusals](issues/done/settling_proposal_refusals.md)

## A public beta

- Goal: RetroDoc tried by a wide public with their own LLM key: installed without Rust, the token volume of a run
  known and capped before it starts, the stacks it supports stated, and the reviews of the testers coming back as
  anonymous feedback.
- Why: only the author has run and read RetroDoc; the feedback of users outside the project is the next evidence the
  claims of `PRODUCT.md` need, and the testers pay their own LLM calls: RetroDoc gives tokens, each tester converts
  them with the prices of their own plan (ADR 0015).
- State: done
- Issues:
  - [beta_on_other_stacks](issues/done/beta_on_other_stacks.md)
  - [token_cap](issues/done/token_cap.md)
  - [default_model_for_the_beta](issues/done/default_model_for_the_beta.md)
  - [prebuilt_binaries](issues/done/prebuilt_binaries.md)
  - [first_run_without_the_repo](issues/done/first_run_without_the_repo.md)
  - [export_the_reviews_as_feedback](issues/done/export_the_reviews_as_feedback.md)
  - [beta_readme_and_feedback_channel](issues/done/beta_readme_and_feedback_channel.md)
  - [readme_of_any_case](issues/done/readme_of_any_case.md)
  - [uncategorized_domain_in_the_web_ui](issues/done/uncategorized_domain_in_the_web_ui.md)
  - [business_resource_left_uncategorized](issues/done/business_resource_left_uncategorized.md)
  - [remote_images_in_the_web_ui](issues/done/remote_images_in_the_web_ui.md)
  - [pass_keeps_the_key_variable_of_its_provider](issues/done/pass_keeps_the_key_variable_of_its_provider.md)
  - [deepseek_flash_before_the_alias_goes](issues/done/deepseek_flash_before_the_alias_goes.md)
  - [readers_name_features_no_domain_publishes](issues/done/readers_name_features_no_domain_publishes.md)
  - [pending_context_keeps_its_domain](issues/done/pending_context_keeps_its_domain.md)
  - [split_the_web_ui_spec](issues/done/split_the_web_ui_spec.md)
