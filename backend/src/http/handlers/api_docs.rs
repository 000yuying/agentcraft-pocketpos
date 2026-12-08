use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/docs", async || {
        include_str!("../../../resources/swagger-ui/index.html").with_header("content-type", "text/html; charset=utf-8")
    });
    route.get("/docs/openapi.json", async || {
        include_str!("../../../../docs/api/openapi.json").with_header("content-type", "application/json")
    });
    route.get("/docs/swagger-ui.css", async || {
        include_str!("../../../resources/swagger-ui/swagger-ui.css")
            .with_header("content-type", "text/css; charset=utf-8")
    });
    route.get("/docs/swagger-ui-bundle.js", async || {
        include_str!("../../../resources/swagger-ui/swagger-ui-bundle.js")
            .with_header("content-type", "text/javascript; charset=utf-8")
    });
    route.get("/docs/swagger-initializer.js", async || {
        include_str!("../../../resources/swagger-ui/swagger-initializer.js")
            .with_header("content-type", "text/javascript; charset=utf-8")
    });
}
