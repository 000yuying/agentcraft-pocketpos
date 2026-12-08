use std::collections::BTreeSet;

use laravel::testing::prelude::*;
use serde_json::Value;

const HTTP_METHODS: &[&str] = &["get", "put", "post", "delete", "options", "head", "patch", "trace"];

fn normalize_path(path: &str) -> String {
    let segments: Vec<_> = path
        .trim_matches('/')
        .split('/')
        .map(|segment| {
            if (segment.starts_with('{') && segment.ends_with('}'))
                || segment.starts_with(':')
                || segment.starts_with('*')
            {
                "{parameter}"
            } else {
                segment
            }
        })
        .collect();
    format!("/{}", segments.join("/"))
}

fn operation(method: &str, path: &str) -> String {
    format!("{} {}", method.to_ascii_uppercase(), normalize_path(path))
}

fn excluded(method: &str, path: &str) -> bool {
    // 逐一排除已核對的網頁／導向及框架端點，其他路由一律納入，避免漏掉新 JSON API。
    matches!(
        (method, path),
        ("GET", "/" | "/login" | "/pos-protected" | "/up" | "/_workflow/resume")
            // 文件頁、靜態資源與規格原檔不是業務 JSON API；只排除確切路徑。
            | ("GET", "/docs" | "/docs/openapi.json" | "/docs/swagger-ui.css"
                | "/docs/swagger-ui-bundle.js" | "/docs/swagger-initializer.js")
            | ("POST", "/broadcasting/auth" | "/_workflow/resume")
            | ("ANY", "/{fallback}" | "/api/{fallback}")
    )
}

#[laravel::test]
async fn registered_routes_match_openapi(app: Application) {
    let spec: Value =
        serde_json::from_str(include_str!("../../docs/api/openapi.json")).expect("OpenAPI 必須可解析為 JSON");
    assert!(
        spec["openapi"]
            .as_str()
            .is_some_and(|version| version.starts_with("3.1.")),
        "OpenAPI 版本必須為 3.1.x"
    );
    let paths = spec["paths"].as_object().expect("paths 必須為物件");
    let mut documented = BTreeSet::new();
    for (path, item) in paths {
        for method in item.as_object().expect("路徑項目必須為物件").keys() {
            if HTTP_METHODS.contains(&method.as_str()) {
                documented.insert(operation(method, path));
            }
        }
    }

    // 此公開集合與框架 route:list 使用相同來源，包含群組前綴與自動註冊路由。
    let mut registered = BTreeSet::new();
    for route in app.routes().iter() {
        for method in &route.methods {
            let method = method.to_ascii_uppercase();
            if method == "HEAD" && route.methods.iter().any(|value| value.eq_ignore_ascii_case("GET")) {
                continue;
            }
            if !excluded(&method, &route.uri) {
                registered.insert(operation(&method, &route.uri));
            }
        }
    }
    let missing: Vec<_> = registered.difference(&documented).collect();
    let stale: Vec<_> = documented.difference(&registered).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "實作有但規格沒有：{missing:#?}\n規格有但實作沒有：{stale:#?}"
    );
}

#[test]
fn docs_exclusion_does_not_hide_other_json_routes() {
    assert!(excluded("GET", "/docs/openapi.json"));
    assert!(!excluded("GET", "/docs/new-api"));
    assert!(!excluded("POST", "/docs"));
}
