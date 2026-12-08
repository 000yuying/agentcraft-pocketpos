use laravel::config::{Env, Section};

#[derive(Debug, Clone, Section)]
pub struct LocalPorts {
    #[env("APP_PORT")]
    pub app_port: Option<u16>,
}

pub fn default_port(name: &str) -> u16 {
    let defaults: serde_json::Value =
        serde_json::from_str(include_str!("../../../scripts/local-ports.json")).expect("有效的預設埠號");
    defaults[name].as_u64().expect("預設埠號為整數") as u16
}

pub fn allowed_origins(env: &Env) -> Vec<String> {
    let port: u16 = env.get("APP_PORT").unwrap_or_else(|| default_port("APP_PORT"));
    assert!(port > 0, "APP_PORT 不可為零");
    vec![format!("http://127.0.0.1:{port}"), format!("http://localhost:{port}")]
}

pub fn app_origin() -> String {
    let port = laravel::config()
        .section::<LocalPorts>()
        .app_port
        .unwrap_or_else(|| default_port("APP_PORT"));
    assert!(port > 0, "APP_PORT 不可為零");
    format!("http://127.0.0.1:{port}")
}
