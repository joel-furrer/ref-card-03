mod api;
mod pages;

use crate::{
    application::{Catalog, CatalogError},
    persistence::Database,
};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, FromRequestParts, Path, Request},
    http::{HeaderValue, StatusCode, header, request::Parts},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Serialize;
use std::time::Duration;
use tower_http::timeout::TimeoutLayer;

type SharedCatalog = std::sync::Arc<dyn Catalog>;

pub fn router(catalog: impl Into<Database>) -> Router {
    let forms = Router::new()
        .route("/jokes", post(pages::create))
        .route("/jokes/{id}", post(pages::update))
        .route("/jokes/{id}/delete", post(pages::delete))
        .route_layer(middleware::from_fn(same_origin_form));
    Router::new()
        .merge(forms)
        .route("/", get(pages::index))
        .route("/jokes/new", get(pages::new_form))
        .route("/jokes/{id}/edit", get(pages::edit_form))
        .route("/style.css", get(stylesheet))
        .route("/database.png", get(database_image))
        .route("/api/v1/jokes", get(api::list).post(api::create))
        .route(
            "/api/v1/jokes/{id}",
            get(api::get).put(api::update).delete(api::delete),
        )
        .route("/healthz", get(|| async { "ok\n" }))
        .layer(DefaultBodyLimit::max(512 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(15),
        ))
        .layer(middleware::map_response(security_headers))
        .with_state(catalog.into().0)
}

async fn stylesheet() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/css")],
        include_str!("../../static/style.css"),
    )
}

async fn database_image() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "image/png")],
        include_bytes!("../../static/database.png").as_slice(),
    )
}

async fn security_headers(mut response: Response) -> Response {
    let headers = response.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(
        "default-src 'self'; script-src 'none'; frame-ancestors 'none'; form-action 'self'; base-uri 'none'"
    ));
    response
}

// Browsers control Fetch Metadata, Origin and Host. Fail closed for ordinary
// form encodings, which a foreign page can submit without a CORS preflight.
async fn same_origin_form(req: Request, next: Next) -> Response {
    let headers = req.headers();
    let allowed = match headers.get("sec-fetch-site") {
        Some(site) => site == "same-origin",
        None => {
            let origin = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok());
            let host = headers.get(header::HOST).and_then(|v| v.to_str().ok());
            matches!((origin.and_then(|v| v.strip_prefix("http://")), host), (Some(a), Some(b)) if a.eq_ignore_ascii_case(b))
        }
    };
    if allowed {
        next.run(req).await
    } else {
        (
            StatusCode::FORBIDDEN,
            "Submit the form from the JokeDB page.",
        )
            .into_response()
    }
}

struct JokeId(i64);

impl<S: Send + Sync> FromRequestParts<S> for JokeId {
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, HttpError> {
        Path::<i64>::from_request_parts(parts, state)
            .await
            .map(|Path(id)| Self(id))
            .map_err(|_| HttpError::new(StatusCode::BAD_REQUEST, "Joke ID must be an integer."))
    }
}

struct HttpError {
    status: StatusCode,
    message: String,
}

impl HttpError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }

    fn body(status: StatusCode) -> Self {
        let message = match status {
            StatusCode::UNSUPPORTED_MEDIA_TYPE => "Unsupported request content type.",
            StatusCode::PAYLOAD_TOO_LARGE => "Request body is too large.",
            StatusCode::UNPROCESSABLE_ENTITY => "Check the field names and value types.",
            _ => "Malformed request body.",
        };
        Self::new(status, message)
    }
}

impl From<CatalogError> for HttpError {
    fn from(error: CatalogError) -> Self {
        let status = match &error {
            CatalogError::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
            CatalogError::NotFound => StatusCode::NOT_FOUND,
            CatalogError::Conflict => StatusCode::CONFLICT,
            CatalogError::Unavailable(cause) => {
                tracing::warn!(error = %cause, "Database temporarily unavailable");
                StatusCode::SERVICE_UNAVAILABLE
            }
            CatalogError::Persistence(cause) => {
                tracing::error!(error = %cause, "Database operation failed");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        Self::new(status, error.to_string())
    }
}

impl IntoResponse for HttpError {
    fn into_response(self) -> Response {
        #[derive(Serialize)]
        struct ErrorBody {
            error: String,
        }
        (
            self.status,
            Json(ErrorBody {
                error: self.message,
            }),
        )
            .into_response()
    }
}
