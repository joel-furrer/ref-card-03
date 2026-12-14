use super::{HttpError, JokeId};
use crate::{
    application::{CatalogError, save_joke},
    domain::{InvalidJoke, Joke, Section},
};
use askama::Template;
use axum::{
    Form,
    extract::{Query, State, rejection::FormRejection},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};
use chrono::Utc;
use serde::Deserialize;

fn render(template: impl Template) -> Result<Html<String>, HttpError> {
    template.render().map(Html).map_err(|error| {
        tracing::error!(%error, "Could not render page");
        HttpError::new(StatusCode::INTERNAL_SERVER_ERROR, "Could not display page.")
    })
}

#[derive(Deserialize)]
pub(super) struct Search {
    #[serde(default)]
    q: String,
}

#[derive(Template)]
#[template(path = "index.html")]
struct Index {
    jokes: Vec<Joke>,
    query: String,
    total: usize,
    average: String,
}

pub(super) async fn index(
    State(db): State<super::SharedCatalog>,
    Query(search): Query<Search>,
) -> Result<Html<String>, HttpError> {
    let mut jokes = db.list().await?;
    let total = jokes.len();
    let average = if total == 0 {
        "0".to_owned()
    } else {
        let sum: i64 = jokes.iter().map(|j| i64::from(j.rating)).sum();
        format!("{:.1}", sum as f64 / total as f64)
    };
    if !search.q.is_empty() {
        let query = search.q.to_lowercase();
        jokes.retain(|j| j.text.to_lowercase().contains(&query));
    }
    render(Index {
        jokes,
        query: search.q,
        total,
        average,
    })
}

#[derive(Deserialize)]
pub(super) struct Fields {
    text: String,
    rating: String,
    creation_date: String,
    section_id: String,
}

#[derive(Template)]
#[template(path = "form.html")]
struct Editor {
    title: &'static str,
    action: String,
    fields: Fields,
    sections: Vec<Section>,
    error: Option<String>,
}

async fn editor(
    db: &super::SharedCatalog,
    id: Option<i64>,
    fields: Fields,
    error: Option<String>,
) -> Result<Html<String>, HttpError> {
    let (title, action) = match id {
        Some(id) => ("Edit joke", format!("/jokes/{id}")),
        None => ("New joke", "/jokes".to_owned()),
    };
    render(Editor {
        title,
        action,
        fields,
        sections: db.sections().await?,
        error,
    })
}

pub(super) async fn new_form(
    State(db): State<super::SharedCatalog>,
) -> Result<Html<String>, HttpError> {
    editor(
        &db,
        None,
        Fields {
            text: String::new(),
            rating: "5".into(),
            creation_date: Utc::now().date_naive().to_string(),
            section_id: String::new(),
        },
        None,
    )
    .await
}

pub(super) async fn edit_form(
    State(db): State<super::SharedCatalog>,
    JokeId(id): JokeId,
) -> Result<Html<String>, HttpError> {
    let joke = db.get(id).await?;
    editor(
        &db,
        Some(id),
        Fields {
            text: joke.text,
            rating: joke.rating.to_string(),
            creation_date: joke.creation_date.to_string(),
            section_id: joke.section.id.to_string(),
        },
        None,
    )
    .await
}

type FormBody = Result<Form<Fields>, FormRejection>;

async fn submit(
    db: super::SharedCatalog,
    id: Option<i64>,
    body: FormBody,
) -> Result<Response, HttpError> {
    let Form(fields) = body.map_err(|e| HttpError::body(e.status()))?;
    let result = async {
        let rating = fields.rating.parse().map_err(|_| InvalidJoke::Rating)?;
        let section = fields
            .section_id
            .parse()
            .map_err(|_| InvalidJoke::Section)?;
        save_joke(
            db.as_ref(),
            id,
            fields.text.clone(),
            rating,
            &fields.creation_date,
            Some(section),
        )
        .await
    }
    .await;
    match result {
        Ok(_) => Ok(Redirect::to("/").into_response()),
        Err(CatalogError::Invalid(error)) => {
            let page = editor(&db, id, fields, Some(error.to_string())).await?;
            Ok((StatusCode::UNPROCESSABLE_ENTITY, page).into_response())
        }
        Err(error) => Err(error.into()),
    }
}

pub(super) async fn create(
    State(db): State<super::SharedCatalog>,
    body: FormBody,
) -> Result<Response, HttpError> {
    submit(db, None, body).await
}

pub(super) async fn update(
    State(db): State<super::SharedCatalog>,
    JokeId(id): JokeId,
    body: FormBody,
) -> Result<Response, HttpError> {
    submit(db, Some(id), body).await
}

pub(super) async fn delete(
    State(db): State<super::SharedCatalog>,
    JokeId(id): JokeId,
) -> Result<Redirect, HttpError> {
    db.delete(id).await?;
    Ok(Redirect::to("/"))
}
