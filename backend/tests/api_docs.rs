use laravel::testing::prelude::*;

const DOC_PATHS: &[&str] = &[
    "/docs",
    "/docs/openapi.json",
    "/docs/swagger-ui.css",
    "/docs/swagger-ui-bundle.js",
    "/docs/swagger-initializer.js",
];

#[laravel::test]
async fn docs_serve_local_assets_and_original_spec(app: Application) {
    for (path, content_type, expected) in [
        (
            "/docs",
            "text/html; charset=utf-8",
            include_str!("../resources/swagger-ui/index.html"),
        ),
        (
            "/docs/openapi.json",
            "application/json",
            include_str!("../../docs/api/openapi.json"),
        ),
        (
            "/docs/swagger-ui.css",
            "text/css; charset=utf-8",
            include_str!("../resources/swagger-ui/swagger-ui.css"),
        ),
        (
            "/docs/swagger-ui-bundle.js",
            "text/javascript; charset=utf-8",
            include_str!("../resources/swagger-ui/swagger-ui-bundle.js"),
        ),
        (
            "/docs/swagger-initializer.js",
            "text/javascript; charset=utf-8",
            include_str!("../resources/swagger-ui/swagger-initializer.js"),
        ),
    ] {
        let response = app.get(path).await;
        response.assert_ok().assert_header("content-type", content_type);
        assert_eq!(response.text(), expected, "{path} 必須回傳內嵌原檔");
    }
    app.get("/docs/unknown.json").await.assert_not_found();
}

fn production_app() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "production"),
            ("SESSION_DRIVER", "memory"),
            ("CACHE_STORE", "memory"),
            ("OTEL_SDK_DISABLED", "true"),
        ])
        .create()
}

#[laravel::test(app = production_app)]
async fn production_does_not_expose_docs(app: Application) {
    assert!(laravel::config().app.env.is_production());
    for path in DOC_PATHS {
        app.get(path).await.assert_not_found();
        assert!(!app.routes().iter().any(|route| route.uri == *path));
    }
}
