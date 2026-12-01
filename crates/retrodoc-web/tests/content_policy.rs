//! The Content-Security-Policy of every response (WEB-127), asked of the router without a
//! socket.

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use retrodoc_render::DocLinks;
use tower::ServiceExt;

const POLICY: &str = "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; \
                      object-src 'none'; base-uri 'none'; form-action 'self'";

// spec: WEB-127
#[tokio::test]
async fn every_response_carries_the_content_security_policy() {
    let requests = [
        (
            "a page",
            StatusCode::OK,
            Request::get("/").body(Body::empty()),
        ),
        (
            "an asset",
            StatusCode::OK,
            Request::get("/assets/style.css").body(Body::empty()),
        ),
        (
            "the not-found page",
            StatusCode::NOT_FOUND,
            Request::get("/nowhere").body(Body::empty()),
        ),
        (
            "a foreign host",
            StatusCode::FORBIDDEN,
            Request::get("/")
                .header(header::HOST, "evil.example")
                .body(Body::empty()),
        ),
        (
            "a cross-site post",
            StatusCode::FORBIDDEN,
            Request::post("/domains/orders")
                .header(header::HOST, "127.0.0.1:8730")
                .header(header::ORIGIN, "http://evil.example")
                .body(Body::empty()),
        ),
    ];
    for (what, expected, request) in requests {
        let response = retrodoc_web::router(
            retrodoc_web::Project::default(),
            None,
            DocLinks::default(),
            Vec::new(),
        )
        .oneshot(request.unwrap())
        .await
        .unwrap();
        assert_eq!(response.status(), expected, "{what}");
        assert_eq!(
            response
                .headers()
                .get(header::CONTENT_SECURITY_POLICY)
                .and_then(|v| v.to_str().ok()),
            Some(POLICY),
            "{what}"
        );
    }
}

// spec: WEB-127 (internal: `htmx` compiles an `hx-on` handler with `new Function`, which the policy blocks in a browser; a test reads the templates, not what a browser runs)
#[test]
fn no_template_holds_a_handler_the_policy_blocks() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        let template = std::fs::read_to_string(&path).unwrap();
        assert!(!template.contains("hx-on"), "{}", path.display());
    }
}
