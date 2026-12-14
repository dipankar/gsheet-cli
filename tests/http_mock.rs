//! Retry, error-mapping, cache-invalidation and sync behaviour against a mocked
//! Sheets API (no network access to Google).

use gsheet_cli::api::SheetsClient;
use gsheet_cli::cache::schema::{CachedCell, CachedSheet, CachedSpreadsheet};
use gsheet_cli::cache::{CacheDb, SyncManager, SyncStatus};
use gsheet_cli::config::CacheConfig;
use serde_json::json;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

const SID: &str = "sheet123";

fn client(server: &MockServer) -> SheetsClient {
    SheetsClient::with_token_and_base_url("test-token".into(), &server.uri()).unwrap()
}

fn google_error(code: u16, status: &str, message: &str) -> serde_json::Value {
    json!({"error": {"code": code, "message": message, "status": status}})
}

async fn requests_to(server: &MockServer) -> usize {
    server.received_requests().await.unwrap_or_default().len()
}

#[tokio::test]
async fn read_retries_on_429_honouring_retry_after() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/v4/spreadsheets/sheet123/values/.*"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "0")
                .set_body_json(google_error(429, "RESOURCE_EXHAUSTED", "Quota exceeded")),
        )
        .up_to_n_times(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/v4/spreadsheets/sheet123/values/.*"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "range": "Sheet1!A1:B1",
            "majorDimension": "ROWS",
            "values": [["a", "b"]]
        })))
        .mount(&server)
        .await;

    let vr = client(&server)
        .get_values(SID, "Sheet1!A1:B1")
        .await
        .unwrap();
    assert_eq!(vr.values.unwrap()[0][1], json!("b"));
    assert_eq!(requests_to(&server).await, 3);
}

#[tokio::test]
async fn persistent_429_maps_to_rate_limited_exit_code() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v4/spreadsheets/sheet123:batchUpdate"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "0")
                .set_body_json(google_error(429, "RESOURCE_EXHAUSTED", "Quota exceeded")),
        )
        .mount(&server)
        .await;

    let err = client(&server).batch_update(SID, vec![]).await.unwrap_err();
    assert_eq!(err.exit_code(), 5, "{err:?}");
    assert_eq!(err.to_json()["error"]["code"], "rate_limited");
    // 1 attempt + default 4 retries: 429s are safe to retry even for writes.
    assert_eq!(requests_to(&server).await, 5);
}

#[tokio::test]
async fn non_idempotent_write_is_not_retried_on_503() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/v4/spreadsheets/sheet123/values/.*:append$"))
        .respond_with(ResponseTemplate::new(503).set_body_json(google_error(
            503,
            "UNAVAILABLE",
            "Backend error",
        )))
        .mount(&server)
        .await;

    let err = client(&server)
        .append_values(SID, "Sheet1", vec![vec![json!("x")]])
        .await
        .unwrap_err();
    assert_eq!(err.exit_code(), 1);
    assert_eq!(requests_to(&server).await, 1, "append must not be replayed");
}

#[tokio::test]
async fn idempotent_write_is_retried_on_503() {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path_regex(r"^/v4/spreadsheets/sheet123/values/.*"))
        .respond_with(
            ResponseTemplate::new(503)
                .insert_header("Retry-After", "0")
                .set_body_json(google_error(503, "UNAVAILABLE", "Backend error")),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path_regex(r"^/v4/spreadsheets/sheet123/values/.*"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "spreadsheetId": SID, "updatedCells": 1, "updatedRange": "Sheet1!A1"
        })))
        .mount(&server)
        .await;

    let res = client(&server)
        .update_values(SID, "Sheet1!A1", vec![vec![json!("v")]])
        .await
        .unwrap();
    assert_eq!(res.updated_cells, 1);
    assert_eq!(requests_to(&server).await, 2);
}

#[tokio::test]
async fn http_statuses_map_to_exit_codes() {
    for (status, google_status, expected) in [
        (400u16, "INVALID_ARGUMENT", 2),
        (401, "UNAUTHENTICATED", 3),
        (403, "PERMISSION_DENIED", 3),
        (404, "NOT_FOUND", 4),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(status).set_body_json(google_error(
                status,
                google_status,
                "nope",
            )))
            .mount(&server)
            .await;
        let err = client(&server).get_spreadsheet(SID).await.unwrap_err();
        assert_eq!(err.exit_code(), expected, "status {status}: {err:?}");
        assert_eq!(
            requests_to(&server).await,
            1,
            "status {status} must not be retried"
        );
    }
}

#[tokio::test]
async fn find_reports_absolute_cell_references() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex(r"^/v4/spreadsheets/sheet123/values/.*"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "range": "Sheet1!B5:C6",
            "values": [["x", "foo"], ["foo"]]
        })))
        .mount(&server)
        .await;

    let matches = client(&server)
        .find_cells(SID, "Sheet1!B5:C6", "^foo$")
        .await
        .unwrap();
    let refs: Vec<String> = matches.iter().map(|m| m.cell_ref()).collect();
    assert_eq!(refs, vec!["C5", "B6"]);
}

fn seeded_cache(dir: &tempfile::TempDir) -> CacheConfig {
    let cfg = CacheConfig {
        db_path: Some(dir.path().join("cache.duckdb")),
        ..Default::default()
    };
    let db = CacheDb::open(&cfg).unwrap();
    db.upsert_spreadsheet(&CachedSpreadsheet {
        id: SID.into(),
        title: "T".into(),
        locale: None,
        time_zone: None,
        last_synced_at: Some(chrono::Utc::now().to_rfc3339()),
        etag: None,
    })
    .unwrap();
    db.upsert_sheet(&CachedSheet {
        spreadsheet_id: SID.into(),
        id: 0,
        title: "Sheet1".into(),
        index: 0,
        sheet_type: "GRID".into(),
        row_count: Some(10),
        column_count: Some(3),
        frozen_row_count: 0,
        frozen_column_count: 0,
        last_synced_at: None,
    })
    .unwrap();
    for (row, col) in [(0, 0), (5, 2)] {
        db.upsert_cell(&CachedCell {
            spreadsheet_id: SID.into(),
            sheet_id: 0,
            row,
            col,
            value: Some(json!("old")),
            formatted_value: None,
            formula: None,
            hyperlink: None,
            note: None,
            cached_at: chrono::Utc::now().to_rfc3339(),
            is_dirty: false,
        })
        .unwrap();
    }
    cfg
}

#[tokio::test]
async fn successful_write_invalidates_local_cache() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = seeded_cache(&dir);

    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"updatedCells": 1})))
        .mount(&server)
        .await;

    client(&server)
        .with_cache_invalidation(&cfg)
        .update_values(SID, "Sheet1!A1", vec![vec![json!("new")]])
        .await
        .unwrap();

    let db = CacheDb::open(&cfg).unwrap();
    assert_eq!(
        db.get_stats().unwrap().cell_count,
        0,
        "stale cells must be dropped"
    );
    assert!(db
        .get_spreadsheet(SID)
        .unwrap()
        .unwrap()
        .last_synced_at
        .is_none());
}

#[tokio::test]
async fn failed_write_leaves_cache_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = seeded_cache(&dir);

    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .respond_with(ResponseTemplate::new(400).set_body_json(google_error(
            400,
            "INVALID_ARGUMENT",
            "bad",
        )))
        .mount(&server)
        .await;

    let _ = client(&server)
        .with_cache_invalidation(&cfg)
        .update_values(SID, "Sheet1!A1", vec![vec![json!("new")]])
        .await
        .unwrap_err();

    let db = CacheDb::open(&cfg).unwrap();
    assert_eq!(db.get_stats().unwrap().cell_count, 2);
}

#[tokio::test]
async fn pull_replaces_cached_cells_and_drops_deleted_sheets() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = seeded_cache(&dir);
    let db = CacheDb::open(&cfg).unwrap();
    // A sheet that no longer exists remotely.
    db.upsert_sheet(&CachedSheet {
        spreadsheet_id: SID.into(),
        id: 99,
        title: "Gone".into(),
        index: 1,
        sheet_type: "GRID".into(),
        row_count: None,
        column_count: None,
        frozen_row_count: 0,
        frozen_column_count: 0,
        last_synced_at: None,
    })
    .unwrap();

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v4/spreadsheets/sheet123"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "spreadsheetId": SID,
            "properties": {"title": "T"},
            "sheets": [{"properties": {"sheetId": 0, "title": "Sheet1", "index": 0,
                "sheetType": "GRID", "gridProperties": {"rowCount": 10, "columnCount": 3}}}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v4/spreadsheets/sheet123/values:batchGet"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "spreadsheetId": SID,
            "valueRanges": [{"range": "Sheet1!A1:A1", "values": [["fresh"]]}]
        })))
        .mount(&server)
        .await;

    let c = client(&server);
    let result = SyncManager::new(&db, &c).pull(SID).await.unwrap();
    assert_eq!(result.status, SyncStatus::Success);
    assert_eq!(result.cells_synced, 1);

    let stats = db.get_stats().unwrap();
    assert_eq!(
        stats.cell_count, 1,
        "cell (5,2) was cleared remotely and must be gone"
    );
    assert_eq!(stats.sheet_count, 1, "deleted sheet must be dropped");
    let cell = db.get_cell(SID, 0, 0, 0).unwrap().unwrap();
    assert_eq!(cell.value, Some(json!("fresh")));
    assert_eq!(
        requests_to(&server).await,
        2,
        "values fetched in one batchGet"
    );
}

#[tokio::test]
async fn failed_push_keeps_dirty_flags() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = seeded_cache(&dir);
    let db = CacheDb::open(&cfg).unwrap();
    db.upsert_cell(&CachedCell {
        spreadsheet_id: SID.into(),
        sheet_id: 0,
        row: 1,
        col: 1,
        value: Some(json!("local edit")),
        formatted_value: None,
        formula: None,
        hyperlink: None,
        note: None,
        cached_at: chrono::Utc::now().to_rfc3339(),
        is_dirty: true,
    })
    .unwrap();

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/v4/spreadsheets/sheet123/values:batchUpdate"))
        .respond_with(ResponseTemplate::new(403).set_body_json(google_error(
            403,
            "PERMISSION_DENIED",
            "no",
        )))
        .mount(&server)
        .await;

    let c = client(&server);
    let err = SyncManager::new(&db, &c).push(SID).await.unwrap_err();
    assert_eq!(err.exit_code(), 3);
    assert_eq!(
        db.get_stats().unwrap().dirty_cell_count,
        1,
        "local edit must not be dropped"
    );
}

#[test]
fn cached_timestamps_round_trip_as_rfc3339() {
    // TIMESTAMP columns used to be read back as String and fail, which broke
    // `cache status`, `cache push` and `get_cell` once anything was synced.
    let dir = tempfile::tempdir().unwrap();
    let cfg = seeded_cache(&dir);
    let db = CacheDb::open(&cfg).unwrap();
    let listed = db.list_spreadsheets().unwrap();
    let ts = listed[0].last_synced_at.clone().expect("timestamp");
    assert!(chrono::DateTime::parse_from_rfc3339(&ts).is_ok(), "{ts}");
    assert!(!gsheet_cli::cache::needs_refresh(Some(&ts), 300));
    assert!(db.get_cell(SID, 0, 0, 0).unwrap().is_some());
}
