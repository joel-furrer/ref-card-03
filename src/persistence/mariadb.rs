use super::{StartupError, joke_from_row};
use crate::{
    application::{Catalog, CatalogError, Change},
    config::{MariaDbConfig, MariaDbTransport},
    domain::{Joke, JokeDetails, Section},
};
use sqlx::{
    ConnectOptions, MySqlConnection, MySqlPool,
    mysql::{MySqlConnectOptions, MySqlPoolOptions, MySqlSslMode},
};
use std::time::Duration;

pub struct MariaDbCatalog(MySqlPool);

impl MariaDbCatalog {
    pub async fn open(config: &MariaDbConfig) -> Result<Self, StartupError> {
        let options = MySqlConnectOptions::new()
            .username(&config.user)
            .password(&config.password)
            .database(&config.name)
            .charset("utf8mb4")
            .disable_statement_logging();
        let options = match &config.transport {
            MariaDbTransport::Tls { host, port, ca } => options
                .host(host)
                .port(*port)
                .ssl_ca(ca)
                .ssl_mode(MySqlSslMode::VerifyIdentity),
            MariaDbTransport::Unix(path) => options.socket(path).ssl_mode(MySqlSslMode::Disabled),
        };
        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(10))
            .connect_with(options)
            .await?;
        sqlx::migrate!("./migrations/mariadb").run(&pool).await?;
        Ok(Self(pool))
    }
}

async fn find(conn: &mut MySqlConnection, id: i64) -> Result<Joke, CatalogError> {
    sqlx::query_as(
        "SELECT j.id, j.text, j.rating, j.creation_date, s.id, s.name
        FROM joke j JOIN section s ON s.id = j.section_id WHERE j.id = ?",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?
    .map(joke_from_row)
    .ok_or(CatalogError::NotFound)
}

#[async_trait::async_trait]
impl Catalog for MariaDbCatalog {
    async fn close(&self) {
        self.0.close().await;
    }
    async fn list(&self) -> Result<Vec<Joke>, CatalogError> {
        let rows = sqlx::query_as(
            "SELECT j.id, j.text, j.rating, j.creation_date, s.id, s.name
            FROM joke j JOIN section s ON s.id = j.section_id ORDER BY j.id",
        )
        .fetch_all(&self.0)
        .await?;
        Ok(rows.into_iter().map(joke_from_row).collect())
    }

    async fn sections(&self) -> Result<Vec<Section>, CatalogError> {
        let rows = sqlx::query_as("SELECT id, name FROM section ORDER BY id")
            .fetch_all(&self.0)
            .await?;
        Ok(rows
            .into_iter()
            .map(|(id, name)| Section { id, name })
            .collect())
    }

    async fn get(&self, id: i64) -> Result<Joke, CatalogError> {
        let mut conn = self.0.acquire().await?;
        find(&mut conn, id).await
    }

    async fn write(&self, change: Change, details: JokeDetails) -> Result<Joke, CatalogError> {
        let mut tx = self.0.begin().await?;
        let id = match change {
            Change::Create { section } => sqlx::query(
                "INSERT INTO joke(text, rating, creation_date, section_id) VALUES (?, ?, ?, ?)",
            )
            .bind(details.text)
            .bind(details.rating)
            .bind(details.date)
            .bind(section)
            .execute(&mut *tx)
            .await?
            .last_insert_id()
            .try_into()
            .map_err(|e| CatalogError::Persistence(Box::new(e)))?,
            Change::Update { id, section } => {
                sqlx::query(
                    "UPDATE joke SET text = ?, rating = ?, creation_date = ?,
                    section_id = coalesce(?, section_id) WHERE id = ?",
                )
                .bind(details.text)
                .bind(details.rating)
                .bind(details.date)
                .bind(section)
                .bind(id)
                .execute(&mut *tx)
                .await?;

                id
            }
        };
        let joke = find(&mut tx, id).await?;
        tx.commit().await?;
        Ok(joke)
    }

    async fn delete(&self, id: i64) -> Result<(), CatalogError> {
        let result = sqlx::query("DELETE FROM joke WHERE id = ?")
            .bind(id)
            .execute(&self.0)
            .await?;
        if result.rows_affected() == 0 {
            return Err(CatalogError::NotFound);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        application::save_joke,
        config::{Config, DatabaseConfig},
        domain::InvalidJoke,
    };

    #[tokio::test]
    #[ignore = "run scripts/test-mariadb in the development shell for an isolated real server"]
    async fn real_mariadb() {
        let DatabaseConfig::MariaDb(mut config) = Config::from_env().unwrap().database else {
            panic!("expected MariaDB test configuration");
        };
        assert_eq!(config.name, "jokedb_test");
        let MariaDbTransport::Tls { host, .. } = &mut config.transport else {
            panic!("expected verified TLS");
        };
        assert_eq!(host, "localhost");
        *host = "127.0.0.1".into(); // Certificate has only a localhost DNS SAN.
        assert!(MariaDbCatalog::open(&config).await.is_err());
        if let MariaDbTransport::Tls { host, .. } = &mut config.transport {
            *host = "localhost".into();
        }
        let db = MariaDbCatalog::open(&config).await.unwrap();
        assert_eq!(db.sections().await.unwrap().len(), 5);
        assert_eq!(db.list().await.unwrap().len(), 20);
        for invalid_update in [
            "UPDATE joke SET rating = 11 WHERE id = 1",
            "UPDATE joke SET creation_date = '0000-00-00' WHERE id = 1",
        ] {
            let error = sqlx::query(invalid_update)
                .execute(&db.0)
                .await
                .unwrap_err();
            assert!(error.as_database_error().is_some());
        }
        let seed = db.get(1).await.unwrap();
        assert!(seed.text.contains("\r\n"));
        let joke = save_joke(&db, None, "🌱 What's new?".into(), 0, "0001-01-01", Some(4))
            .await
            .unwrap();
        assert_eq!(joke.creation_date.to_string(), "0001-01-01");
        assert_eq!(joke.text, "🌱 What's new?");
        let edited = save_joke(&db, Some(joke.id), "edited".into(), 10, "2024-02-29", None)
            .await
            .unwrap();
        assert_eq!(edited.section.id, 4);
        assert!(matches!(
            save_joke(
                &db,
                Some(joke.id),
                "invalid".into(),
                1,
                "2025-01-01",
                Some(100)
            )
            .await,
            Err(CatalogError::Invalid(InvalidJoke::Section))
        ));
        assert_eq!(db.get(joke.id).await.unwrap().text, "edited");
        db.delete(1).await.unwrap();
        db.close().await;
        let db = MariaDbCatalog::open(&config).await.unwrap();
        assert_eq!(db.list().await.unwrap().len(), 20);
        assert!(matches!(db.get(1).await, Err(CatalogError::NotFound)));
        db.delete(joke.id).await.unwrap();
        assert!(matches!(
            db.delete(joke.id).await,
            Err(CatalogError::NotFound)
        ));
        db.close().await;
    }
}
