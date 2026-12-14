use super::*;
use crate::application::save_joke;
use tempfile::tempdir;

#[tokio::test]
async fn migrations_and_writes_survive_reopen() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("catalog.sqlite3");
    let db = SqliteCatalog::open(&path).await.unwrap();
    assert_eq!(db.sections().await.unwrap().len(), 5);
    assert_eq!(db.list().await.unwrap().len(), 20);
    let seed = db.get(1).await.unwrap();
    assert!(seed.text.contains("\r\n"));
    assert_eq!(seed.section.name, "Schwarzer Humor");
    assert_eq!(seed.creation_date.to_string(), "2026-09-28");
    let text = "What's a SQL parameter?\nA value.";
    let joke = save_joke(&db, None, text.into(), 10, "2024-02-29", Some(5))
        .await
        .unwrap();
    assert_eq!(joke.text, text);
    assert_eq!(joke.section.name, "Wortspiele");
    let edited = save_joke(&db, Some(joke.id), "Edited".into(), 0, "2024-03-01", None)
        .await
        .unwrap();
    assert_eq!(edited.section.id, 5);
    assert_eq!(edited.rating, 0);
    assert!(matches!(
        save_joke(
            &db,
            Some(joke.id),
            "Rejected".into(),
            5,
            "2024-03-02",
            Some(999)
        )
        .await,
        Err(CatalogError::Invalid(InvalidJoke::Section))
    ));
    db.delete(1).await.unwrap();
    db.close().await;
    let db = SqliteCatalog::open(&path).await.unwrap();
    assert_eq!(db.list().await.unwrap().len(), 20);
    assert!(matches!(db.get(1).await, Err(CatalogError::NotFound)));
    assert!(matches!(db.delete(1).await, Err(CatalogError::NotFound)));
    assert!(matches!(
        save_joke(&db, Some(1), "Missing".into(), 1, "2024-01-01", None).await,
        Err(CatalogError::NotFound)
    ));
    let joke = db.get(joke.id).await.unwrap();
    assert_eq!(joke.text, "Edited");
    assert_eq!(joke.creation_date.to_string(), "2024-03-01");
}

#[tokio::test]
async fn sqlite_enforces_constraints_and_wal() {
    let dir = tempdir().unwrap();
    let db = SqliteCatalog::open(&dir.path().join("jokes.db"))
        .await
        .unwrap();
    let mode: String = sqlx::query_scalar("PRAGMA journal_mode")
        .fetch_one(&db.0)
        .await
        .unwrap();
    assert_eq!(mode, "wal");
    for (text, rating, date, section) in [
        ("", 0, "2024-02-29", 1),
        ("  \t\n", 0, "2024-02-29", 1),
        ("x", 11, "2024-02-29", 1),
        ("x", 1, "2023-02-29", 1),
        ("x", 1, "2024-13-01", 1),
        ("x", 1, "2024-02-29", 0),
    ] {
        let err =
            sqlx::query("INSERT INTO joke(text,rating,creation_date,section_id) VALUES(?,?,?,?)")
                .bind(text)
                .bind(rating)
                .bind(date)
                .bind(section)
                .execute(&db.0)
                .await
                .unwrap_err();
        assert!(
            err.as_database_error()
                .is_some_and(|e| e.is_check_violation() || e.is_foreign_key_violation())
        );
    }
    assert_eq!(db.list().await.unwrap().len(), 20);
    assert!(
        sqlx::query("DELETE FROM section WHERE id=1")
            .execute(&db.0)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn concurrent_creates_return_their_own_rows() {
    let dir = tempdir().unwrap();
    let db = SqliteCatalog::open(&dir.path().join("jokes.db"))
        .await
        .unwrap();
    let mut tasks = tokio::task::JoinSet::new();
    for i in 0..12 {
        let db = db.clone();
        tasks.spawn(async move {
            let text = format!("Concurrent joke {i}");
            let joke = save_joke(&db, None, text.clone(), 5, "2025-12-31", Some(3))
                .await
                .unwrap();
            assert_eq!(joke.text, text);
            joke.id
        });
    }
    let mut ids = std::collections::HashSet::new();
    while let Some(result) = tasks.join_next().await {
        assert!(ids.insert(result.unwrap()));
    }
    assert_eq!(db.list().await.unwrap().len(), 32);
}

#[tokio::test]
async fn incompatible_existing_schema_survives_failed_migration() {
    use sqlx::Connection;
    let dir = tempdir().unwrap();
    let path = dir.path().join("existing.sqlite3");
    let options = SqliteConnectOptions::new()
        .filename(&path)
        .create_if_missing(true);
    let mut conn = SqliteConnection::connect_with(&options).await.unwrap();
    sqlx::raw_sql("CREATE TABLE joke (original TEXT); INSERT INTO joke VALUES ('existing data');")
        .execute(&mut conn)
        .await
        .unwrap();

    assert!(matches!(
        SqliteCatalog::open(&path).await,
        Err(StartupError::Migrations(_))
    ));
    let original: String = sqlx::query_scalar("SELECT original FROM joke")
        .fetch_one(&mut conn)
        .await
        .unwrap();
    assert_eq!(original, "existing data");
    let partial: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sqlite_schema WHERE name = 'section'")
            .fetch_one(&mut conn)
            .await
            .unwrap();
    assert_eq!(partial, 0);
}
