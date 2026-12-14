//! Separate test binary: it sets GSHEET_MAX_RETRIES, which must not leak into
//! the retry tests in http_mock.rs.

use gsheet_cli::api::SheetsClient;
use gsheet_cli::error::Error;

const SID: &str = "sheet123";

#[tokio::test]
async fn connection_refused_maps_to_network_exit_code() {
    // Bind and drop a listener to get a port with nothing behind it.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    std::env::set_var("GSHEET_MAX_RETRIES", "0");
    let c = SheetsClient::with_token_and_base_url("t".into(), &format!("http://127.0.0.1:{port}"))
        .unwrap();
    let err = c.get_spreadsheet(SID).await.unwrap_err();
    std::env::remove_var("GSHEET_MAX_RETRIES");
    assert!(matches!(err, Error::Network(_)), "{err:?}");
    assert_eq!(err.exit_code(), 6);
}
