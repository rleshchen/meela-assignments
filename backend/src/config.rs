use anyhow::Result;
use serde::Deserialize;
use std::net::{IpAddr, Ipv4Addr};
use dotenv::dotenv;

fn default_port() -> u16 {8000}

fn default_listen_address() -> IpAddr {
    IpAddr::V4(Ipv4Addr::UNSPECIFIED)
}


#[derive(Deserialize, Debug, Clone)]
pub struct EnvConfig {
    #[serde(default = "default_port", alias = "port")]
    pub port: u16,
    #[serde(default = "default_listen_address")]
    pub listen_address: IpAddr,
    #[serde(alias = "database_url")]
    pub database_url: String
}

pub fn configure() -> Result<EnvConfig> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    match dotenv() {
        Ok(_) => {}
        // Ignore missing .env
        Err(dotenv::Error::Io(ref e)) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            Err(e)?;
        }
    }

    envy::from_env::<EnvConfig>().map_err(Into::into)
}
