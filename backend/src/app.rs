use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, config| {
            let docs_enabled = !config.app.env.is_production();
            routing
                .web(move |route| {
                    if docs_enabled {
                        crate::http::handlers::api_docs::routes(route);
                    }
                    routes::web::routes(route);
                })
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies = config.section::<crate::config::demo::Demo>().proxies();
            if let Err(error) = middleware.try_trust_proxies(&proxies) {
                tracing::warn!("TRUSTED_PROXIES 格式錯誤，不信任任何代理：{error}");
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
