use crate::api::handlers;
use crate::api::middleware;
use crate::api::openapi;
use crate::service::AppState;
use axum::{
    middleware as axum_middleware,
    response::{Html, Redirect},
    routing::{get, post, put, delete},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use std::path::PathBuf;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use tokio::fs;

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let auth_state = middleware::AuthState {
        db_pool: state.db_pool.clone(),
        config: state.config.clone(),
    };

    let public_routes = Router::new()
        .route("/api/auth/login", post(handlers::auth::login))
        .route("/api/auth/refresh", post(handlers::auth::refresh_token));

    let location_routes = Router::new()
        .route("/api/v1/ws", get(handlers::location_ws::connect))
        .with_state(state.clone());

    let protected_routes = Router::new()
        .route("/api/auth/current", get(handlers::auth::current_user))
        .route("/api/dashboard/stats", get(handlers::dashboard::get_dashboard_stats))
        .route("/api/settings", get(handlers::settings::get_settings))
        .route("/api/settings", put(handlers::settings::update_settings))
        .route("/api/virstak/status", get(handlers::settings::bridge_status))
        .route("/api/virstak/pair", post(handlers::settings::pair))
        .route("/api/devices", get(handlers::devices::list_devices))
        .route("/api/device-links", get(handlers::devices::list_device_links))
        .route("/api/devices", post(handlers::devices::create_device))
        .route("/api/devices/:id", get(handlers::devices::get_device))
        .route("/api/devices/:id", put(handlers::devices::update_device))
        .route("/api/devices/:id", delete(handlers::devices::delete_device))
        .route("/api/devices/:id/status", get(handlers::devices::get_device_status))
        .route("/api/devices/:id/test", post(handlers::devices::test_connection))
        .route("/api/devices/test-params", post(handlers::devices_test::test_connection_params))
        .route("/api/device-types", get(handlers::device_types::get_device_types))
        .route("/api/device-protocols", get(handlers::device_types::get_device_protocols))
        .route("/api/operations", get(handlers::operations::list_operations))
        .route("/api/operations/:id", get(handlers::operations::get_operation))
        .route("/api/users", get(handlers::users::list_users))
        .route("/api/users", post(handlers::users::create_user))
        .route("/api/users/:id", get(handlers::users::get_user))
        .route("/api/users/:id", put(handlers::users::update_user))
        .route("/api/users/:id", delete(handlers::users::delete_user))
        
        .layer(axum_middleware::from_fn_with_state(
            auth_state.clone(),
            middleware::auth_middleware,
        ))
        .with_state(state.clone());

    let command_routes = Router::new()
        .route("/api/v1/commands", post(handlers::commands::submit_command_v1).get(handlers::commands::list_commands_v1))
        .route("/api/v1/commands/:id", get(handlers::commands::get_command_v1))
        .layer(axum_middleware::from_fn_with_state(
            auth_state.clone(),
            middleware::auth_middleware_bearer_or_basic,
        ))
        .with_state(state.clone());

    let swagger_router = SwaggerUi::new("/swagger-ui")
        .url("/api-docs/openapi.json", openapi::ApiDoc::openapi());

    async fn root_redirect() -> Redirect {
        Redirect::permanent("/ui")
    }

    fn get_wwwroot_path() -> PathBuf {
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                let wwwroot = exe_dir.join("wwwroot");
                if wwwroot.exists() {
                    return wwwroot;
                }
            }
        }

        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("wwwroot")
    }

    async fn spa_fallback() -> Html<String> {
        let wwwroot_path = get_wwwroot_path().join("index.html");

        match fs::read_to_string(wwwroot_path).await {
            Ok(html) => Html(html),
            Err(_) => Html("<html><body><h1>404 Not Found</h1></body></html>".to_string()),
        }
    }

    let wwwroot_path = get_wwwroot_path();

    let ui_routes = Router::new()
        .nest_service("/", ServeDir::new(wwwroot_path))
        .fallback(spa_fallback);

    Router::new()
        .route("/", get(root_redirect))
        .merge(swagger_router)
        .merge(public_routes)
        .merge(location_routes)
        .nest("/ui", ui_routes)
        .merge(command_routes)
        .merge(protected_routes)
        .layer(cors)
        .with_state(state)
}
