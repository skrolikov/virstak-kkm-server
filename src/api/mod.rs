pub mod routes;
pub mod handlers;
pub mod middleware;
pub mod openapi;

use crate::service::AppState;
use std::net::SocketAddr;

pub async fn start_server(state: AppState, host: &str, port: u16) -> anyhow::Result<()> {
    crate::bridge::spawn(state.clone()).await;
    let app = routes::create_router(state);

    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;

    tracing::info!("Starting {} on {}", crate::PRODUCT_NAME, addr);

    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(err)
            if err.kind() == std::io::ErrorKind::AddrInUse || err.raw_os_error() == Some(10048) =>
        {
            anyhow::bail!(
                "порт {addr} уже занят. Служба OpenKKMServer, скорее всего, уже запущена — остановите её через иконку в трее или смените порт в settings.json. ({err})"
            );
        }
        Err(err) => return Err(err.into()),
    };
    axum::serve(listener, app).await?;

    Ok(())
}
