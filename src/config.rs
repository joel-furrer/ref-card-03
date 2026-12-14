use std::{
    env,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
};
use thiserror::Error;
use tracing_subscriber::EnvFilter;

pub struct Config {
    pub address: SocketAddr,
    pub database_path: PathBuf,
    pub log_filter: EnvFilter,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("{0} must contain valid Unicode")]
    Encoding(&'static str),
    #[error("HOST must be an IPv4 or IPv6 address")]
    Host,
    #[error("PORT must be a number between 1 and 65535")]
    Port,
    #[error("DATABASE_PATH must name a persistent database file")]
    DatabasePath,
    #[error("RUST_LOG must contain valid tracing filter directives")]
    LogFilter,
}

fn value(name: &'static str, default: &str) -> Result<String, ConfigError> {
    match env::var(name) {
        Ok(value) => Ok(value),
        Err(env::VarError::NotPresent) => Ok(default.to_owned()),
        Err(env::VarError::NotUnicode(_)) => Err(ConfigError::Encoding(name)),
    }
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::parse(
            &value("HOST", "127.0.0.1")?,
            &value("PORT", "8080")?,
            &value("DATABASE_PATH", "jokedb.sqlite3")?,
            &value("RUST_LOG", "info")?,
        )
    }

    fn parse(host: &str, port: &str, db: &str, log: &str) -> Result<Self, ConfigError> {
        let ip = host.parse::<IpAddr>().map_err(|_| ConfigError::Host)?;
        let port = port
            .parse::<u16>()
            .ok()
            .filter(|n| *n != 0)
            .ok_or(ConfigError::Port)?;
        if db.trim().is_empty() || db == ":memory:" || db.starts_with("file:") {
            return Err(ConfigError::DatabasePath);
        }
        if log.trim().is_empty() {
            return Err(ConfigError::LogFilter);
        }
        let log_filter = EnvFilter::try_new(log).map_err(|_| ConfigError::LogFilter)?;
        Ok(Self {
            address: SocketAddr::new(ip, port),
            database_path: db.into(),
            log_filter,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn configuration_rejects_invalid_values() {
        for (host, port, path, log) in [
            ("localhost", "80", "db", "info"),
            ("::1", "0", "db", "info"),
            ("::1", "65536", "db", "info"),
            ("::1", "80", ":memory:", "info"),
            ("::1", "80", "file:temp?mode=memory", "info"),
            ("::1", "80", " ", "info"),
            ("::1", "80", "db", "jokedb=garbage"),
        ] {
            assert!(Config::parse(host, port, path, log).is_err());
        }
        assert!(Config::parse("::1", "8080", "/tmp/example.db", "warn,jokedb=info").is_ok());
    }
}
