//! The answers that refuse the key or the credit of the account, and the
//! message they end on (FRE-2, FRE-3, FRE-6, FRE-7, FRE-9).

use retrodoc_core::config::LlmConfig;

use super::super::OpenRouterProvider;
use super::{http, provider, request, serve};
use crate::{LlmError, LlmProvider};

const OPENROUTER_401: &str = r#"{"error":{"message":"User not found.","code":401}}"#;
const DEEPSEEK_401: &str = r#"{"error":{"message":"Authentication Fails, Your api key: ****0000 is invalid","type":"authentication_error"}}"#;
const NO_CREDIT_402: &str = r#"{"error":{"message":"Insufficient credits. Add more using https://openrouter.ai/settings/credits","code":402}}"#;

/// A provider built from `config` with the key `key` in `variable`, sending to `endpoint`.
fn configured(config: &LlmConfig, variable: &str, key: &str, endpoint: &str) -> OpenRouterProvider {
    std::env::set_var(variable, key);
    let provider = OpenRouterProvider::from_config(config).unwrap();
    std::env::remove_var(variable);
    provider.with_endpoint(endpoint)
}

fn config(provider: &str, variable: &str, base_url: Option<&str>) -> LlmConfig {
    LlmConfig {
        provider: provider.to_string(),
        api_key_env: variable.to_string(),
        model: "m".to_string(),
        base_url: base_url.map(str::to_string),
        ..LlmConfig::default()
    }
}

// spec: FRE-2, FRE-7, FRE-9 (internal: the provider's own endpoint cannot be served by a test, only its answer)
#[tokio::test]
async fn a_refused_key_names_its_variable_and_the_provider_and_is_not_sent_again() {
    let (endpoint, requests) = serve(vec![
        http("401 Unauthorized", OPENROUTER_401),
        http("200 OK", super::OK_BODY),
    ]);
    let variable = "RETRODOC_TEST_REFUSED_KEY";
    let key = "sk-or-v1-secret-value-of-the-key";
    let provider = configured(
        &config("openrouter", variable, None),
        variable,
        key,
        &endpoint,
    );
    let mut request = request();
    request.json_schema = Some(crate::ResponseSchema {
        name: "answer".to_string(),
        schema: serde_json::json!({"type": "object"}),
    });

    let error = provider.complete(request).await.unwrap_err();

    assert!(matches!(error, LlmError::KeyRefused { .. }), "{error:?}");
    let message = error.to_string();
    for expected in [
        variable,
        "OpenRouter",
        "User not found.",
        "check the key",
        "provider",
    ] {
        assert!(
            message.contains(expected),
            "{expected:?} missing from: {message}"
        );
    }
    assert!(!message.contains(key), "the key is printed: {message}");
    assert!(!message.contains("\"code\""), "raw JSON in: {message}");
    assert_eq!(
        requests.try_iter().count(),
        1,
        "the refused request was sent again"
    );
}

// spec: FRE-3, FRE-7, FRE-9 (internal: the provider's own endpoint cannot be served by a test, only its answer)
#[tokio::test]
async fn no_credit_says_so_and_that_the_same_command_resumes() {
    let (endpoint, requests) = serve(vec![
        http("402 Payment Required", NO_CREDIT_402),
        http("200 OK", super::OK_BODY),
    ]);
    let variable = "RETRODOC_TEST_NO_CREDIT_KEY";
    let key = "sk-or-v1-another-secret";
    let provider = configured(
        &config("openrouter", variable, None),
        variable,
        key,
        &endpoint,
    );

    let error = provider.complete(request()).await.unwrap_err();

    assert!(matches!(error, LlmError::NoCredit { .. }), "{error:?}");
    let message = error.to_string();
    for expected in [
        "no credit",
        "Insufficient credits",
        "same command",
        "resumes",
    ] {
        assert!(
            message.contains(expected),
            "{expected:?} missing from: {message}"
        );
    }
    assert!(!message.contains(key), "the key is printed: {message}");
    assert_eq!(
        requests.try_iter().count(),
        1,
        "the refused request was sent again"
    );
}

// spec: FRE-6 (internal: the shape is read on the provider's own endpoint, which a test cannot serve)
#[tokio::test]
async fn an_openrouter_key_refused_by_deepseek_names_the_provider_that_takes_it() {
    let (endpoint, _requests) = serve(vec![http("401 Unauthorized", DEEPSEEK_401)]);
    let variable = "RETRODOC_TEST_OPENROUTER_KEY_ON_DEEPSEEK";
    let provider = configured(
        &config("deepseek", variable, None),
        variable,
        "sk-or-v1-0000",
        &endpoint,
    );

    let message = provider.complete(request()).await.unwrap_err().to_string();

    assert!(message.contains("DeepSeek"), "{message}");
    assert!(message.contains("OpenRouter key"), "{message}");
    assert!(message.contains(r#"provider = "openrouter""#), "{message}");
    assert!(
        message.contains(r#"api_key_env = "OPENROUTER_API_KEY""#),
        "{message}"
    );
    assert!(
        message.contains(r#"model = "deepseek/deepseek-v4.1-flash""#),
        "{message}"
    );
}

// spec: FRE-6 (internal: the shape is read on the provider's own endpoint, which a test cannot serve)
#[tokio::test]
async fn a_deepseek_key_refused_by_openrouter_names_the_provider_that_takes_it() {
    let (endpoint, _requests) = serve(vec![http("401 Unauthorized", OPENROUTER_401)]);
    let variable = "RETRODOC_TEST_DEEPSEEK_KEY_ON_OPENROUTER";
    let provider = configured(
        &config("openrouter", variable, None),
        variable,
        "sk-0123456789abcdef",
        &endpoint,
    );

    let message = provider.complete(request()).await.unwrap_err().to_string();

    assert!(message.contains(r#"provider = "deepseek""#), "{message}");
    assert!(
        message.contains(r#"api_key_env = "DEEPSEEK_API_KEY""#),
        "{message}"
    );
    assert!(message.contains(r#"model = "deepseek-flash""#), "{message}");
    assert!(
        message.contains(r#"reasoning_effort = "none""#),
        "{message}"
    );
}

// spec: FRE-6 (internal: a unit of the provider's error, with no binary path to a refused base_url worth its cost)
#[tokio::test]
async fn a_key_refused_by_a_base_url_holds_no_guess_on_the_provider() {
    let (endpoint, _requests) = serve(vec![http("401 Unauthorized", OPENROUTER_401)]);
    let variable = "RETRODOC_TEST_KEY_ON_BASE_URL";
    let provider = configured(
        &config("deepseek", variable, Some(&endpoint)),
        variable,
        "sk-or-v1-0000",
        &endpoint,
    );

    let message = provider.complete(request()).await.unwrap_err().to_string();

    assert!(message.contains(&endpoint), "{message}");
    assert!(!message.contains("OpenRouter key"), "{message}");
}

// spec: FRE-2 (internal: a unit of the provider's error)
#[tokio::test]
async fn a_forbidden_answer_stays_a_generic_error() {
    let (endpoint, _requests) = serve(vec![http(
        "403 Forbidden",
        r#"{"error":{"message":"Your input was flagged"}}"#,
    )]);
    let provider = provider(&endpoint);

    let error = provider.complete(request()).await.unwrap_err();

    assert!(matches!(error, LlmError::InvalidResponse(_)), "{error:?}");
}
