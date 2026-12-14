use super::{HttpError, JokeId};
use crate::{application::save_joke, domain::Joke};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct SectionRef {
    id: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Input {
    text: String,
    #[serde(default)]
    rating: i32,
    creation_date: String,
    section: Option<SectionRef>,
}

type Payload = Result<Json<Input>, JsonRejection>;

async fn save(
    db: super::SharedCatalog,
    id: Option<i64>,
    body: Payload,
) -> Result<Json<Joke>, HttpError> {
    let Json(input) = body.map_err(|e| HttpError::body(e.status()))?;
    Ok(Json(
        save_joke(
            db.as_ref(),
            id,
            input.text,
            input.rating,
            &input.creation_date,
            input.section.map(|s| s.id),
        )
        .await?,
    ))
}

pub(super) async fn list(
    State(db): State<super::SharedCatalog>,
) -> Result<Json<Vec<Joke>>, HttpError> {
    Ok(Json(db.list().await?))
}

pub(super) async fn get(
    State(db): State<super::SharedCatalog>,
    JokeId(id): JokeId,
) -> Result<Json<Joke>, HttpError> {
    Ok(Json(db.get(id).await?))
}

pub(super) async fn create(
    State(db): State<super::SharedCatalog>,
    body: Payload,
) -> Result<(StatusCode, Json<Joke>), HttpError> {
    Ok((StatusCode::CREATED, save(db, None, body).await?))
}

pub(super) async fn update(
    State(db): State<super::SharedCatalog>,
    JokeId(id): JokeId,
    body: Payload,
) -> Result<Json<Joke>, HttpError> {
    save(db, Some(id), body).await
}

pub(super) async fn delete(
    State(db): State<super::SharedCatalog>,
    JokeId(id): JokeId,
) -> Result<StatusCode, HttpError> {
    db.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}
