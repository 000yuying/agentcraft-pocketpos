use app::config::local_ports::default_port;
use laravel::testing::prelude::*;

fn custom_ports() -> Application {
    app::testing::configure().with_env("APP_PORT", "19420").create()
}

#[laravel::test(app = custom_ports)]
async fn custom_port_controls_redirect_and_cors(app: Application) {
    app.get("/login")
        .await
        .assert_header("location", "http://127.0.0.1:19420/login");
    app.get("/api/version")
        .header("origin", "http://localhost:19420")
        .await
        .assert_header("access-control-allow-origin", "http://localhost:19420");
    let laravel::config::cors::Allowed::Only(origins) = &laravel::config().cors.origins else {
        panic!("CORS 不可允許萬用來源");
    };
    assert_eq!(origins.len(), 2);
}

#[laravel::test]
async fn default_port_controls_redirect(app: Application) {
    let origin = format!("http://127.0.0.1:{}/login", default_port("APP_PORT"));
    app.get("/login").await.assert_header("location", origin.as_str());
}
