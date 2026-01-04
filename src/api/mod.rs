pub mod routes;
pub mod handlers;
pub mod middleware;
pub mod openapi;

use crate::service::AppState;
use axum::{
    middleware as axum_middleware,
    routing::{get, post, put, delete},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use std::net::SocketAddr;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

pub async fn start_server(state: AppState, host: &str, port: u16) -> anyhow::Result<()> {
    let app = create_router(state);

    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;
    
    tracing::info!("Starting server on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn create_router(state: AppState) -> Router {
    // CORS layer
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Auth state for middleware
    let auth_state = middleware::AuthState {
        db_pool: state.db_pool.clone(),
        config: state.config.clone(),
    };

    // Public routes (no authentication required)
    let public_routes = Router::new()
        .route("/api/auth/login", post(handlers::auth::login))
        .route("/api/auth/refresh", post(handlers::auth::refresh_token));

    // Protected routes (authentication required)
    let protected_routes = Router::new()
        .route("/api/auth/current", get(handlers::auth::current_user))
        
        // Dashboard routes
        .route("/api/dashboard/stats", get(handlers::dashboard::get_dashboard_stats))
        
        // Settings routes
        .route("/api/settings", get(handlers::settings::get_settings))
        .route("/api/settings", put(handlers::settings::update_settings))
        
        // Device routes
        .route("/api/devices", get(handlers::devices::list_devices))
        .route("/api/devices", post(handlers::devices::create_device))
        .route("/api/devices/:id", get(handlers::devices::get_device))
        .route("/api/devices/:id", put(handlers::devices::update_device))
        .route("/api/devices/:id", delete(handlers::devices::delete_device))
        .route("/api/devices/:id/status", get(handlers::devices::get_device_status))
        .route("/api/devices/:id/test", post(handlers::devices::test_connection))
        .route("/api/devices/test-params", post(handlers::devices_test::test_connection_params))

        // Device types routes
        .route("/api/device-types", get(handlers::device_types::get_device_types))
        .route("/api/device-protocols", get(handlers::device_types::get_device_protocols))

        // Command routes
        .route("/api/commands", post(handlers::commands::submit_command))
        .route("/api/commands/:id", get(handlers::commands::get_command))
        
        // Operation routes
        .route("/api/operations", get(handlers::operations::list_operations))
        .route("/api/operations/:id", get(handlers::operations::get_operation))
        
        // User routes
        .route("/api/users", get(handlers::users::list_users))
        .route("/api/users", post(handlers::users::create_user))
        .route("/api/users/:id", get(handlers::users::get_user))
        .route("/api/users/:id", put(handlers::users::update_user))
        .route("/api/users/:id", delete(handlers::users::delete_user))
        
        .layer(axum_middleware::from_fn_with_state(
            auth_state,
            middleware::auth_middleware,
        ))
        .with_state(state.clone());

    // Swagger UI
    let swagger_router = SwaggerUi::new("/swagger-ui")
        .url("/api-docs/openapi.json", openapi::ApiDoc::openapi());

    // Combine routes
    Router::new()
        .merge(swagger_router)
        .merge(public_routes)
        .merge(protected_routes)
        // Serve static files (frontend)
        .nest_service("/", ServeDir::new("wwwroot"))
        .layer(cors)
        .with_state(state)
}
