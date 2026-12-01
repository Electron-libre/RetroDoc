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
        ("a page", Request::get("/").body(Body::empty())),
        (
            "an asset",
            Request::get("/assets/style.css").body(Body::empty()),
        ),
        (
            "the not-found page",
            Request::get("/nowhere").body(Body::empty()),
        ),
        (
            "a foreign host",
            Request::get("/")
                .header(header::HOST, "evil.example")
                .body(Body::empty()),
        ),
        (
            "a cross-site post",
            Request::post("/domains/orders")
                .header(header::HOST, "127.0.0.1:8730")
                .header(header::ORIGIN, "http://evil.example")
                .body(Body::empty()),
        ),
    ];
    for (what, request) in requests {
        let response = retrodoc_web::router(
            retrodoc_web::Project::default(),
            None,
            DocLinks::default(),
            Vec::new(),
        )
        .oneshot(request.unwrap())
        .await
        .unwrap();
        let status = response.status();
        assert!(
            status == StatusCode::OK
                || status == StatusCode::NOT_FOUND
                || status == StatusCode::FORBIDDEN,
            "{what}: {status}"
        );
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
