use crate::application::{Catalog, CatalogError, Change};
use crate::domain::{InvalidJoke, Joke, JokeDetails, Section};
use chrono::NaiveDate;
use std::sync::Arc;
mod mariadb;
pub use mariadb::MariaDbCatalog;

#[derive(Clone)]
pub struct Database(pub(crate) Arc<dyn Catalog>);

impl Database {
    pub async fn close(&self) {
        self.0.close().await;
    }
}

impl From<SqliteCatalog> for Database {
    fn from(db: SqliteCatalog) -> Self {
        Self(Arc::new(db))
    }
}
impl From<MariaDbCatalog> for Database {
    fn from(db: MariaDbCatalog) -> Self {
        Self(Arc::new(db))
    }
}
use sqlx::{
    ConnectOptions, SqliteConnection, SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};
use std::{path::Path, time::Duration};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StartupError {
    #[error("Could not open the database or acquire the migration lock")]
    Database(#[from] sqlx::Error),
    #[error("Could not apply database migrations")]
    Migrations(#[from] sqlx::migrate::MigrateError),
}

#[derive(Clone)]
pub struct SqliteCatalog(SqlitePool);

impl SqliteCatalog {
    pub async fn open(path: &Path) -> Result<Self, StartupError> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(Duration::from_secs(5))
            .disable_statement_logging();
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .acquire_timeout(Duration::from_secs(5))
            .connect_with(options)
            .await?;
        // SQLite's SQLx migrator has no advisory lock. Serialize discovery and
        // application of pending migrations even during overlapping startups.
        let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
        sqlx::migrate!("./migrations/sqlite").run(&mut *tx).await?;
        tx.commit().await?;
        Ok(Self(pool))
    }

    pub async fn close(&self) {
        self.0.close().await;
    }
}

impl From<sqlx::Error> for CatalogError {
    fn from(error: sqlx::Error) -> Self {
        if let Some(db) = error.as_database_error() {
            if db.is_foreign_key_violation() {
                return InvalidJoke::Section.into();
            }
            if db.is_unique_violation() || db.is_check_violation() {
                return Self::Conflict;
            }
            // The low byte of an extended SQLite result code is its primary code.
            let primary = db
                .code()
                .and_then(|s| s.parse::<i32>().ok())
                .map(|n| n & 0xff);
            if db.try_downcast_ref::<sqlx::sqlite::SqliteError>().is_some()
                && matches!(primary, Some(5 | 6))
            {
                return Self::Unavailable(Box::new(error));
            }
        }
        match error {
            sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed => {
                Self::Unavailable(Box::new(error))
            }
            _ => Self::Persistence(Box::new(error)),
        }
    }
}

type JokeRow = (i64, String, i32, NaiveDate, i64, String);

fn joke_from_row((id, text, rating, creation_date, section_id, name): JokeRow) -> Joke {
    Joke {
        id,
        text,
        rating,
        creation_date,
        section: Section {
            id: section_id,
            name,
        },
    }
}

async fn find(conn: &mut SqliteConnection, id: i64) -> Result<Joke, CatalogError> {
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
impl Catalog for SqliteCatalog {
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
            .last_insert_rowid(),
            Change::Update { id, section } => {
                let result = sqlx::query(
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
                if result.rows_affected() == 0 {
                    return Err(CatalogError::NotFound);
                }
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
mod tests;
