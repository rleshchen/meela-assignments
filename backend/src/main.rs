mod config;
mod server;
pub mod types;

use crate::config::configure;
use crate::server::start_server;
use anyhow::Result;
use sqlx::postgres::PgPoolOptions;
use std::net::SocketAddr;

#[tokio::main]
pub async fn main() -> Result<()> {
    let config = configure()?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&*config.database_url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    tokio::select! {
        res = start_server(
            SocketAddr::new(config.listen_address, config.port),
            &pool,
        ) => res,
         _ = tokio::signal::ctrl_c() => {
            log::info!("Shutdown signal received");
            Ok(())
        }
    }
}
