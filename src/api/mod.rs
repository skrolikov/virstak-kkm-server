pub mod routes;
pub mod handlers;
pub mod middleware;
pub mod openapi;

use crate::service::AppState;
use std::net::SocketAddr;

pub async fn start_server(state: AppState, host: &str, port: u16) -> anyhow::Result<()> {
    let app = routes::create_router(state);

    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;
    
    tracing::info!("Starting server on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
