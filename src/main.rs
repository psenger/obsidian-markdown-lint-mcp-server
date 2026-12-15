use std::{env, error::Error, net::IpAddr};

use obsidian_markdown_lint_mcp_server::server::{MarkdownServer, http_router};
use rmcp::{
    ServiceExt,
    service::ServerInitializeError,
    transport::{stdio_pipes, streamable_http_server::StreamableHttpServerConfig},
};
use tokio::{net::TcpListener, signal};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [] => serve_stdio().await,
        [arg] if arg == "--http" => serve_http().await,
        [arg] if arg == "--help" || arg == "-h" => {
            println!(
                "Usage: {} [--http]\n\nThe default transport is stdio. With --http, serve /mcp on MCP_BIND_ADDRESS and PORT.",
                env!("CARGO_PKG_NAME")
            );
            Ok(())
        }
        [arg] if arg == "--version" || arg == "-V" => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        _ => Err("Unknown arguments. Use --help for usage.".into()),
    }
}

async fn serve_stdio() -> Result<(), Box<dyn Error>> {
    match MarkdownServer::default().serve(stdio_pipes()).await {
        Ok(server) => {
            server.waiting().await?;
        }
        Err(ServerInitializeError::ConnectionClosed(_)) => {}
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

async fn serve_http() -> Result<(), Box<dyn Error>> {
    let address = env::var("MCP_BIND_ADDRESS")
        .as_deref()
        .unwrap_or("127.0.0.1")
        .parse::<IpAddr>()?;
    let port = env::var("PORT")
        .as_deref()
        .unwrap_or("3000")
        .parse::<u16>()?;
    let listener = TcpListener::bind((address, port)).await?;
    let config = StreamableHttpServerConfig::default();
    let cancellation = config.cancellation_token.clone();
    let app = http_router(config);
    eprintln!(
        "{} listening at http://{}/mcp",
        env!("CARGO_PKG_NAME"),
        listener.local_addr()?
    );
    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            wait_for_shutdown().await;
            cancellation.cancel();
        })
        .await?;
    Ok(())
}

async fn wait_for_shutdown() {
    #[cfg(unix)]
    {
        use signal::unix::{SignalKind, signal};
        if let Ok(mut terminate) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = signal::ctrl_c() => {}
                _ = terminate.recv() => {}
            }
            return;
        }
    }
    let _ = signal::ctrl_c().await;
}
