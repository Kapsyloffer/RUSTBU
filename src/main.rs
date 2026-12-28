use axum::{routing::get, Router};
use clap::Parser;
use rustbu::networking::{game_holder::GameHolder, handle_socket::*};

/// Command line arguments
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Use this flag to run as just a server (default False)
    #[arg(long, default_value_t = false)]
    server: bool,

    /// Set hosting ip (Default 0.0.0.0)
    #[arg(long, default_value = "0.0.0.0")]
    host: String,

    /// Set port (Default 4444)
    #[arg(long, default_value_t = 4444)]
    port: u16,
}

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let args = Args::parse();

    if args.server {
        run_server(&args.host, args.port).await?;
    } else {
        tokio::task::spawn_blocking(rustbu::tui::main_menu::MainMenu::run).await??;
    }
    Ok(())
}

async fn run_server(host: &str, port: u16) -> color_eyre::Result<()> {
    let game_holder = GameHolder::new();
    game_holder.spawn_cleanup();
    let app = Router::new()
        .route("/ws", get(handler))
        .with_state(game_holder);

    let address = format!("{host}:{port}");
    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("Running server on {address}");
    axum::serve(listener, app).await?;
    Ok(())
}
