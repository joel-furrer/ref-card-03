use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    response::Response,
};
use jokedb::{persistence::SqliteCatalog, router};
use serde_json::{Value, json};
use tempfile::{TempDir, tempdir};
use tower::ServiceExt;

async fn fixture() -> (TempDir, Router) {
    let dir = tempdir().unwrap();
    let catalog = SqliteCatalog::open(&dir.path().join("jokedb.sqlite3"))
        .await
        .unwrap();
    (dir, router(catalog))
}

async fn request(
    app: &Router,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: impl Into<Body>,
) -> Response {
    let mut builder = Request::builder().method(method).uri(path);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    app.clone()
        .oneshot(builder.body(body.into()).unwrap())
        .await
        .unwrap()
}

const JSON: &[(&str, &str)] = &[("content-type", "application/json")];
const FORM: &[(&str, &str)] = &[
    ("content-type", "application/x-www-form-urlencoded"),
    ("sec-fetch-site", "same-origin"),
];
const API: &str = "/api/v1/jokes";

async fn text(response: Response) -> String {
    String::from_utf8(
        to_bytes(response.into_body(), 1024 * 1024)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap()
}

async fn json_response(response: Response, status: u16) -> Value {
    assert_eq!(response.status(), status);
    assert_eq!(response.headers()["content-type"], "application/json");
    serde_json::from_str(&text(response).await).unwrap()
}

#[tokio::test]
async fn legacy_api_crud_and_status_codes() {
    let (_dir, app) = fixture().await;
    let all = json_response(request(&app, "GET", API, &[], "").await, 200).await;
    assert_eq!(all.as_array().unwrap().len(), 20);
    let mut input = json!({"id":1, "text":"A 'joke'", "rating":9, "creationDate":"2024-02-29", "section":{"id":2,"name":"ignored"}});
    let joke = json_response(
        request(&app, "POST", API, JSON, input.to_string()).await,
        201,
    )
    .await;
    assert_eq!(joke["section"], json!({"id":2,"name":"Flachwitze"}));
    let id = joke["id"].as_i64().unwrap();
    assert!(id > 20);
    let path = format!("{API}/{id}");
    assert_eq!(
        json_response(request(&app, "GET", &path, &[], "").await, 200).await,
        joke
    );
    input.as_object_mut().unwrap().remove("section");
    input["text"] = "Edited".into();
    let edited = json_response(
        request(&app, "PUT", &path, JSON, input.to_string()).await,
        200,
    )
    .await;
    assert_eq!(edited["text"], "Edited");
    assert_eq!(edited["section"], joke["section"]);
    input["section"] = json!({"id":3});
    let edited = json_response(
        request(&app, "PUT", &path, JSON, input.to_string()).await,
        200,
    )
    .await;
    assert_eq!(edited["section"]["name"], "Alltag");
    let deleted = request(&app, "DELETE", &path, &[], "").await;
    assert_eq!(deleted.status(), 204);
    assert_eq!(text(deleted).await, "");
    for method in ["GET", "PUT", "DELETE"] {
        assert_eq!(
            request(&app, method, &path, JSON, input.to_string())
                .await
                .status(),
            404
        );
    }
}

#[tokio::test]
async fn malformed_invalid_and_oversize_requests() {
    let (_dir, app) = fixture().await;
    let valid = json!({"text":"ok","rating":0,"creationDate":"2024-01-01","section":{"id":1}});
    for (field, value) in [
        ("text", json!(" ")),
        ("rating", json!(11)),
        ("rating", json!("5")),
        ("creationDate", json!("2024-02-30")),
        ("section", Value::Null),
        ("section", json!({"id":999})),
    ] {
        let mut input = valid.clone();
        input[field] = value;
        let body = json_response(
            request(&app, "POST", API, JSON, input.to_string()).await,
            422,
        )
        .await;
        assert!(body["error"].is_string());
    }
    assert_eq!(request(&app, "POST", API, JSON, "{").await.status(), 400);
    assert_eq!(
        request(&app, "POST", API, FORM, valid.to_string())
            .await
            .status(),
        415
    );
    assert_eq!(
        request(&app, "POST", API, JSON, " ".repeat(512 * 1024 + 1))
            .await
            .status(),
        413
    );
    assert_eq!(
        request(&app, "GET", "/api/v1/jokes/bad", &[], "")
            .await
            .status(),
        400
    );
    assert_eq!(
        request(&app, "PATCH", "/api/v1/jokes/1", &[], "")
            .await
            .status(),
        405
    );
}

#[tokio::test]
async fn browser_forms_preserve_values_escape_html_and_redirect() {
    let (_dir, app) = fixture().await;
    let new = text(request(&app, "GET", "/jokes/new", &[], "").await).await;
    assert!(new.contains("Flachwitze"));
    let fields =
        "text=%3Cscript%3Eunique%3C%2Fscript%3E&rating=7&creation_date=2024-02-29&section_id=4";
    let invalid = request(
        &app,
        "POST",
        "/jokes",
        FORM,
        fields.replace("rating=7", "rating=12"),
    )
    .await;
    assert_eq!(invalid.status(), 422);
    let html = text(invalid).await;
    assert!(html.contains("rating between 0 and 10"));
    assert!(html.contains("unique"));
    assert!(!html.contains("<script>"));
    let created = request(&app, "POST", "/jokes", FORM, fields).await;
    assert_eq!(created.status(), 303);
    assert_eq!(created.headers()["location"], "/");
    let page = text(request(&app, "GET", "/?q=UNIQUE", &[], "").await).await;
    assert!(page.contains("21 jokes"));
    assert!(page.contains("unique"));
    assert!(!page.contains("<script>") && !page.contains("Bumerang"));
    let edit = text(request(&app, "GET", "/jokes/21/edit", &[], "").await).await;
    assert!(edit.contains("value=\"4\" selected") && edit.contains("unique"));
    let edit = request(
        &app,
        "POST",
        "/jokes/21",
        FORM,
        fields.replace("unique", "revised"),
    )
    .await;
    assert_eq!(edit.status(), 303);
    let empty = text(request(&app, "GET", "/?q=UNIQUE", &[], "").await).await;
    assert!(empty.contains("No jokes found"));
    let deleted = request(&app, "POST", "/jokes/21/delete", FORM, "").await;
    assert_eq!(deleted.status(), 303);
    assert_eq!(deleted.headers()["location"], "/");
    assert_eq!(
        request(&app, "GET", "/jokes/21/edit", &[], "")
            .await
            .status(),
        404
    );
}

#[tokio::test]
async fn cross_origin_and_ambiguous_forms_cannot_mutate() {
    let (_dir, app) = fixture().await;
    for path in ["/jokes", "/jokes/1", "/jokes/1/delete"] {
        for headers in [
            vec![],
            vec![("host", "localhost"), ("origin", "null")],
            vec![("host", "localhost"), ("origin", "http://localhost.evil")],
            vec![("sec-fetch-site", "same-site")],
            vec![("sec-fetch-site", "cross-site")],
        ] {
            assert_eq!(
                request(&app, "POST", path, &headers, "").await.status(),
                403
            );
        }
    }
    assert_eq!(
        request(&app, "GET", "/api/v1/jokes/1", &[], "")
            .await
            .status(),
        200
    );
    let fallback = [
        ("host", "localhost:8080"),
        ("origin", "http://localhost:8080"),
    ];
    assert_eq!(
        request(&app, "POST", "/jokes/1/delete", &fallback, "")
            .await
            .status(),
        303
    );
}

#[tokio::test]
async fn health_and_embedded_assets() {
    let (_dir, app) = fixture().await;
    let health = request(&app, "GET", "/healthz", &[], "").await;
    assert_eq!(health.status(), StatusCode::OK);
    assert_eq!(text(health).await, "ok\n");
    for (path, mime) in [("/style.css", "text/css"), ("/database.png", "image/png")] {
        let asset = request(&app, "GET", path, &[], "").await;
        assert_eq!(asset.status(), 200);
        assert_eq!(asset.headers()["content-type"], mime);
    }
}

#[tokio::test]
async fn database_outage_returns_safe_errors_and_liveness_still_responds() {
    let dir = tempdir().unwrap();
    let catalog = SqliteCatalog::open(&dir.path().join("private-path.sqlite3"))
        .await
        .unwrap();
    let app = router(catalog.clone());
    catalog.close().await;
    let result = json_response(request(&app, "GET", API, &[], "").await, 503).await;
    assert_eq!(result, json!({"error":"Database temporarily unavailable."}));
    assert_eq!(
        request(&app, "GET", "/healthz", &[], "").await.status(),
        200
    );
}
