pub mod routes;
pub mod handlers;
pub mod middleware;
pub mod openapi;

use crate::service::AppState;
use axum::{
    middleware as axum_middleware,
    response::{Html, Redirect},
    routing::{get, post, put, delete},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use std::net::SocketAddr;
use std::path::PathBuf;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use tokio::fs;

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

    // Root redirect to /ui
    async fn root_redirect() -> Redirect {
        Redirect::permanent("/ui")
    }

    // Helper function to get wwwroot path
    // Try executable directory first (for Windows services), then current directory
    fn get_wwwroot_path() -> PathBuf {
        // Try to get path from executable directory (works for Windows services)
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                let wwwroot = exe_dir.join("wwwroot");
                if wwwroot.exists() {
                    return wwwroot;
                }
            }
        }
        
        // Fallback to current directory
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("wwwroot")
    }

    // Fallback handler for SPA - returns index.html for /ui/* routes
    async fn spa_fallback() -> Html<String> {
        let wwwroot_path = get_wwwroot_path().join("index.html");
        
        match fs::read_to_string(wwwroot_path).await {
            Ok(html) => Html(html),
            Err(_) => Html("<html><body><h1>404 Not Found</h1></body></html>".to_string()),
        }
    }

    // UI routes - serve static files with SPA fallback
    // Note: When using .nest("/ui", ...), requests to /ui/* become /* in the nested router
    // Use absolute path for wwwroot to ensure files are found regardless of working directory
    let wwwroot_path = get_wwwroot_path();
    
    let ui_routes = Router::new()
        .nest_service("/", ServeDir::new(wwwroot_path))
        .fallback(spa_fallback);

    // Combine routes - order matters!
    // Public routes first, then UI, then protected routes
    Router::new()
        .route("/", get(root_redirect))
        .merge(swagger_router)
        .merge(public_routes)
        // Serve frontend at /ui path with SPA fallback (public, no auth required)
        // Must be before protected_routes to avoid auth middleware
        .nest("/ui", ui_routes)
        .merge(protected_routes)
        .layer(cors)
        .with_state(state)
}
