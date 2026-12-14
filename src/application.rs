use crate::domain::{InvalidJoke, Joke, JokeDetails, Section};
use std::error::Error;
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum CatalogError {
    #[error(transparent)]
    Invalid(#[from] InvalidJoke),
    #[error("Joke not found.")]
    NotFound,
    #[error("The change conflicts with existing data.")]
    Conflict,
    #[error("Database temporarily unavailable.")]
    Unavailable(#[source] Box<dyn Error + Send + Sync>),
    #[error("Database operation failed.")]
    Persistence(#[source] Box<dyn Error + Send + Sync>),
}

pub(crate) enum Change {
    Create { section: i64 },
    Update { id: i64, section: Option<i64> },
}

#[async_trait::async_trait]
pub(crate) trait Catalog: Send + Sync {
    async fn close(&self);
    async fn list(&self) -> Result<Vec<Joke>, CatalogError>;
    async fn get(&self, id: i64) -> Result<Joke, CatalogError>;
    async fn sections(&self) -> Result<Vec<Section>, CatalogError>;
    async fn write(&self, change: Change, details: JokeDetails) -> Result<Joke, CatalogError>;
    async fn delete(&self, id: i64) -> Result<(), CatalogError>;
}

pub(crate) async fn save_joke(
    catalog: &dyn Catalog,
    id: Option<i64>,
    text: String,
    rating: i32,
    creation_date: &str,
    section: Option<i64>,
) -> Result<Joke, CatalogError> {
    let details = JokeDetails::new(text, rating, creation_date)?;
    if section.is_some_and(|value| value <= 0) {
        return Err(InvalidJoke::Section.into());
    }
    let change = match id {
        Some(id) => Change::Update { id, section },
        None => Change::Create {
            section: section.ok_or(InvalidJoke::Section)?,
        },
    };
    catalog.write(change, details).await
}
