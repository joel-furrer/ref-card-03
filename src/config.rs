use std::{
    env,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
};
use thiserror::Error;
use tracing_subscriber::EnvFilter;

pub struct Config {
    pub address: SocketAddr,
    pub database: DatabaseConfig,
    pub log_filter: EnvFilter,
}

pub enum DatabaseConfig {
    Sqlite(PathBuf),
    MariaDb(MariaDbConfig),
}

pub enum MariaDbTransport {
    Tls {
        host: String,
        port: u16,
        ca: PathBuf,
    },
    Unix(PathBuf),
}

pub struct MariaDbConfig {
    pub transport: MariaDbTransport,
    pub user: String,
    pub password: String,
    pub name: String,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("DATABASE_BACKEND must be sqlite or mariadb")]
    Backend,
    #[error("{0} is required for MariaDB")]
    Required(&'static str),
    #[error("Set either DATABASE_SOCKET for local use or DATABASE_HOST for verified TLS")]
    Transport,
    #[error("DATABASE_PORT must be a number between 1 and 65535")]
    DatabasePort,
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
        let database = database_config(|name| match env::var(name) {
            Ok(s) => Ok(Some(s)),
            Err(env::VarError::NotPresent) => Ok(None),
            Err(_) => Err(ConfigError::Encoding(name)),
        })?;
        Self::parse(
            &value("HOST", "127.0.0.1")?,
            &value("PORT", "8080")?,
            database,
            &value("RUST_LOG", "info")?,
        )
    }

    fn parse(
        host: &str,
        port: &str,
        database: DatabaseConfig,
        log: &str,
    ) -> Result<Self, ConfigError> {
        let ip = host.parse::<IpAddr>().map_err(|_| ConfigError::Host)?;
        let port = port
            .parse::<u16>()
            .ok()
            .filter(|n| *n != 0)
            .ok_or(ConfigError::Port)?;
        if log.trim().is_empty() {
            return Err(ConfigError::LogFilter);
        }
        let log_filter = EnvFilter::try_new(log).map_err(|_| ConfigError::LogFilter)?;
        Ok(Self {
            address: SocketAddr::new(ip, port),
            database,
            log_filter,
        })
    }
}

fn database_config(
    get: impl Fn(&'static str) -> Result<Option<String>, ConfigError>,
) -> Result<DatabaseConfig, ConfigError> {
    let required = |key| {
        get(key)?
            .filter(|s| !s.is_empty())
            .ok_or(ConfigError::Required(key))
    };
    match get("DATABASE_BACKEND")?.as_deref().unwrap_or("sqlite") {
        "sqlite" => {
            let path = get("DATABASE_PATH")?.unwrap_or_else(|| "jokedb.sqlite3".into());
            if path.trim().is_empty() || path == ":memory:" || path.starts_with("file:") {
                return Err(ConfigError::DatabasePath);
            }
            Ok(DatabaseConfig::Sqlite(path.into()))
        }
        "mariadb" => {
            let transport = match (get("DATABASE_SOCKET")?, get("DATABASE_HOST")?) {
                (Some(path), None) if !path.is_empty() => MariaDbTransport::Unix(path.into()),
                (None, Some(host)) if !host.trim().is_empty() => {
                    let port = get("DATABASE_PORT")?
                        .unwrap_or_else(|| "3306".into())
                        .parse::<u16>()
                        .ok()
                        .filter(|p| *p != 0)
                        .ok_or(ConfigError::DatabasePort)?;
                    MariaDbTransport::Tls {
                        host,
                        port,
                        ca: required("DATABASE_CA")?.into(),
                    }
                }
                _ => return Err(ConfigError::Transport),
            };
            let password = match transport {
                MariaDbTransport::Unix(_) => get("DATABASE_PASSWORD")?.unwrap_or_default(),
                MariaDbTransport::Tls { .. } => required("DATABASE_PASSWORD")?,
            };
            Ok(DatabaseConfig::MariaDb(MariaDbConfig {
                transport,
                password,
                user: required("DATABASE_USER")?,
                name: required("DATABASE_NAME")?,
            }))
        }
        _ => Err(ConfigError::Backend),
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
            let database = database_config(|k| Ok((k == "DATABASE_PATH").then(|| path.to_owned())));
            assert!(
                database
                    .and_then(|db| Config::parse(host, port, db, log))
                    .is_err()
            );
        }
        assert!(
            Config::parse(
                "::1",
                "8080",
                DatabaseConfig::Sqlite("/tmp/example.db".into()),
                "warn,jokedb=info"
            )
            .is_ok()
        );
    }

    #[test]
    fn mariadb_requires_a_verified_transport_and_preserves_password_bytes() {
        let mut env = std::collections::HashMap::from([
            ("DATABASE_BACKEND", "mariadb"),
            ("DATABASE_HOST", "db.example"),
            ("DATABASE_USER", "user"),
            ("DATABASE_NAME", "jokedb"),
            ("DATABASE_PASSWORD", " x:'$#%\\ !"),
        ]);
        let parse = |env: &std::collections::HashMap<&str, &str>| {
            database_config(|k| Ok(env.get(k).map(|v| (*v).to_owned())))
        };
        assert!(matches!(
            parse(&env),
            Err(ConfigError::Required("DATABASE_CA"))
        ));
        env.insert("DATABASE_CA", "ca.pem");
        let Ok(DatabaseConfig::MariaDb(db)) = parse(&env) else {
            panic!("expected MariaDB");
        };
        assert_eq!(db.password, env["DATABASE_PASSWORD"]);
        env.insert("DATABASE_PORT", "65536");
        assert!(matches!(parse(&env), Err(ConfigError::DatabasePort)));
        env.insert("DATABASE_SOCKET", "/tmp/test.sock");
        assert!(matches!(parse(&env), Err(ConfigError::Transport)));
        env.insert("DATABASE_BACKEND", "other");
        assert!(matches!(parse(&env), Err(ConfigError::Backend)));
    }
}
