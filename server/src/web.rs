//! Serve the interface with revalidation so updates never leave an older page in the cache.

use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::{Router, middleware};
use std::path::Path;
use tower_http::services::{ServeDir, ServeFile};

pub fn router(directory: &Path) -> Router {
    Router::new()
        .fallback_service(
            ServeDir::new(directory).fallback(ServeFile::new(directory.join("index.html"))),
        )
        .layer(middleware::map_response(revalidate))
}

async fn revalidate(response: Response) -> impl IntoResponse {
    ([(header::CACHE_CONTROL, "no-cache")], response)
}

#[cfg(test)]
mod tests {
    use crate::app::{App, Shared};
    use crate::test_support;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode, header};
    use axum::response::Response;
    use std::fs;
    use tower::ServiceExt;

    fn fixture() -> (tempfile::TempDir, Shared) {
        let dir = tempfile::tempdir().unwrap();
        let mut config = test_support::config(&dir.path().join("data"));
        config.web_dir = dir.path().join("web");
        fs::create_dir_all(config.web_dir.join("assets")).unwrap();
        fs::write(config.web_dir.join("index.html"), "<h1>old page</h1>").unwrap();
        fs::write(config.web_dir.join("assets/app.js"), "console.log('app')").unwrap();
        fs::write(
            config.web_dir.join("assets/app.css"),
            "body { color: black }",
        )
        .unwrap();
        let app = App::open(config).unwrap();
        (dir, app)
    }

    async fn request(app: &Shared, method: &str, path: &str, etag: Option<&str>) -> Response {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::HOST, "127.0.0.1:7979");
        if let Some(etag) = etag {
            request = request.header(header::IF_NONE_MATCH, etag);
        }
        crate::build_router(app.clone(), &app.config)
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn interface_files_revalidate_including_spa_fallback_and_head() {
        let (_dir, app) = fixture();
        for method in ["GET", "HEAD"] {
            for path in [
                "/",
                "/index.html",
                "/chapter/one",
                "/assets/app.js",
                "/assets/app.css",
            ] {
                let response = request(&app, method, path, None).await;
                assert_eq!(response.status(), StatusCode::OK, "{method} {path}");
                assert_eq!(
                    response
                        .headers()
                        .get(header::CACHE_CONTROL)
                        .and_then(|v| v.to_str().ok()),
                    Some("no-cache"),
                    "{method} {path} must revalidate after an update"
                );
            }
        }
    }

    #[tokio::test]
    async fn unchanged_files_keep_conditional_caching_and_changed_pages_are_returned() {
        let (_dir, app) = fixture();
        let response = request(&app, "GET", "/", None).await;
        let etag = response.headers()[header::ETAG]
            .to_str()
            .unwrap()
            .to_string();
        let unchanged = request(&app, "GET", "/", Some(&etag)).await;
        assert_eq!(unchanged.status(), StatusCode::NOT_MODIFIED);
        assert_eq!(
            unchanged
                .headers()
                .get(header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("no-cache")
        );
        let updated = "<h1>updated interface after installation</h1>";
        fs::write(app.config.web_dir.join("index.html"), updated).unwrap();
        let changed = request(&app, "GET", "/", Some(&etag)).await;
        assert_eq!(changed.status(), StatusCode::OK);
        assert_eq!(to_bytes(changed.into_body(), 4096).await.unwrap(), updated);
    }
}
