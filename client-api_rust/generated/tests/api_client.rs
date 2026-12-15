// THIS FILE IS NOT AUTO GENERATED
//! Client side tests that need no SIRIUS, the counterpart of test_api_client.py and
//! test_multipart_serialization.py (Python) and test_api_client.R and test_serialization.R (R).
//!
//! Requests go to a local socket that records them and answers with a canned response.

use std::collections::HashMap;

use serde_json::{json, Value};
use sirius_client::apis::Error;
use sirius_client::models::{
    BasicSpectrum, Deviation, LcmsSubmissionParameters, SpectralLibrarySearch, StructureCandidateFormula,
    ZodiacEdgeFilterThresholds,
};
use sirius_client::{Api, SiriusApi, SiriusSdk};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

/// A request as received by [`serve_once`].
struct Request {
    /// request line, e.g. `GET /api/info HTTP/1.1`
    line: String,
    /// header names in lower case
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

/// Answers the next request on a fresh local port with `status`, `content_type` and `body`.
/// Returns an API client for that port and the recorded request.
async fn serve_once(status: u16, content_type: &'static str, body: &'static str) -> (SiriusApi, JoinHandle<Request>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind local port");
    let api = SiriusSdk::new().connect(&format!("http://{}", listener.local_addr().expect("local address")));
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.expect("accept");
        let request = read_request(&mut stream).await;
        let response = format!(
            "HTTP/1.1 {status} Canned\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(response.as_bytes()).await.expect("write response");
        request
    });
    (api, server)
}

async fn read_request(stream: &mut TcpStream) -> Request {
    let mut buffer = Vec::new();
    let head_end = loop {
        if let Some(end) = find(&buffer, b"\r\n\r\n", 0) {
            break end;
        }
        read_more(stream, &mut buffer).await;
    };
    let head = String::from_utf8_lossy(&buffer[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let line = lines.next().unwrap_or_default().to_owned();
    let headers: HashMap<String, String> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_owned()))
        .collect();

    let mut position = head_end + 4;
    let mut body = Vec::new();
    if let Some(length) = headers.get("content-length") {
        let length: usize = length.parse().expect("content-length");
        while buffer.len() < position + length {
            read_more(stream, &mut buffer).await;
        }
        body.extend_from_slice(&buffer[position..position + length]);
    } else if headers.get("transfer-encoding").is_some_and(|t| t.contains("chunked")) {
        loop {
            let line_end = loop {
                if let Some(end) = find(&buffer, b"\r\n", position) {
                    break end;
                }
                read_more(stream, &mut buffer).await;
            };
            let size_field = String::from_utf8_lossy(&buffer[position..line_end]);
            let size = usize::from_str_radix(size_field.split(';').next().unwrap_or_default().trim(), 16).expect("chunk size");
            position = line_end + 2;
            if size == 0 {
                break;
            }
            while buffer.len() < position + size + 2 {
                read_more(stream, &mut buffer).await;
            }
            body.extend_from_slice(&buffer[position..position + size]);
            position += size + 2;
        }
    }
    Request { line, headers, body }
}

async fn read_more(stream: &mut TcpStream, buffer: &mut Vec<u8>) {
    let mut chunk = [0u8; 8192];
    let read = stream.read(&mut chunk).await.expect("read request");
    assert!(read > 0, "connection closed before the request was complete");
    buffer.extend_from_slice(&chunk[..read]);
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    haystack.get(from..)?.windows(needle.len()).position(|w| w == needle).map(|i| i + from)
}

/// The parts of a multipart/form-data body as (lower case headers, content).
fn multipart_parts(request: &Request) -> Vec<(String, String)> {
    let content_type = &request.headers["content-type"];
    let boundary = content_type.split("boundary=").nth(1).expect("multipart boundary").trim_matches('"');
    let body = String::from_utf8_lossy(&request.body);
    body.split(&format!("--{boundary}"))
        .filter_map(|part| part.strip_prefix("\r\n"))
        .filter_map(|part| part.split_once("\r\n\r\n"))
        .map(|(headers, content)| (headers.to_ascii_lowercase(), content.strip_suffix("\r\n").unwrap_or(content).to_owned()))
        .collect()
}

/// The JSON of the part named `parameters`, which has to be sent as application/json.
fn parameters_part(request: &Request) -> Value {
    let parts = multipart_parts(request);
    let (headers, content) = parts
        .iter()
        .find(|(headers, _)| headers.contains("name=\"parameters\""))
        .expect("no multipart part named 'parameters'");
    assert!(headers.contains("content-type: application/json"), "parameters part is not JSON: {headers}");
    serde_json::from_str(content).expect("parameters part is valid JSON")
}

fn lcms_parameters() -> LcmsSubmissionParameters {
    let mut deviation = Deviation::new();
    deviation.ppm = Some(10.0);
    deviation.absolute = Some(0.005);
    let mut parameters = LcmsSubmissionParameters::new();
    parameters.align_lcms_runs = Some(false);
    parameters.noise_intensity = Some(0.05);
    parameters.trace_max_mass_deviation = Some(Some(Box::new(deviation)));
    parameters
}

fn input_file() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.updater/clientTests/Data/Kaempferol.ms")
}

const IMPORT_RESULT: &str = r#"{"affectedCompoundIds":[],"affectedAlignedFeatureIds":[]}"#;

// --- multipart serialization (test_multipart_serialization.py) ---

#[tokio::test]
async fn import_ms_run_data_uses_schema_property_names() {
    let (api, server) = serve_once(200, "application/json", IMPORT_RESULT).await;
    api.projects_api().import_ms_run_data("p", vec![input_file()], lcms_parameters()).await.expect("import");
    let parameters = parameters_part(&server.await.expect("server"));

    let keys: Vec<&String> = parameters.as_object().expect("parameters object").keys().collect();
    assert!(keys.iter().any(|k| *k == "alignLCMSRuns"), "keys: {keys:?}");
    assert!(keys.iter().any(|k| *k == "noiseIntensity"), "keys: {keys:?}");
    assert!(!keys.iter().any(|k| k.contains('_')), "Rust field names leaked into the request: {keys:?}");
}

#[tokio::test]
async fn import_ms_run_data_keeps_the_caller_values() {
    let (api, server) = serve_once(200, "application/json", IMPORT_RESULT).await;
    api.projects_api().import_ms_run_data("p", vec![input_file()], lcms_parameters()).await.expect("import");
    let parameters = parameters_part(&server.await.expect("server"));

    assert_eq!(parameters["alignLCMSRuns"], json!(false));
    assert_eq!(parameters["noiseIntensity"], json!(0.05));
}

#[tokio::test]
async fn nested_models_are_serialised_as_objects() {
    let (api, server) = serve_once(200, "application/json", IMPORT_RESULT).await;
    api.projects_api().import_ms_run_data("p", vec![input_file()], lcms_parameters()).await.expect("import");
    let parameters = parameters_part(&server.await.expect("server"));

    assert_eq!(parameters["traceMaxMassDeviation"], json!({"ppm": 10.0, "absolute": 0.005}));
}

#[tokio::test]
async fn import_ms_run_data_as_job_serialises_the_same_way() {
    let (api, server) = serve_once(200, "application/json", r#"{"id":"1"}"#).await;
    api.projects_api()
        .import_ms_run_data_as_job("p", vec![input_file()], lcms_parameters(), None)
        .await
        .expect("import as job");
    let parameters = parameters_part(&server.await.expect("server"));

    assert_eq!(parameters["alignLCMSRuns"], json!(false));
    assert!(!parameters.as_object().expect("object").keys().any(|k| k.contains('_')));
}

#[tokio::test]
async fn every_input_file_is_sent() {
    let (api, server) = serve_once(200, "application/json", IMPORT_RESULT).await;
    api.projects_api()
        .import_preprocessed_data("p", vec![input_file(), input_file()], None, None)
        .await
        .expect("import");
    let request = server.await.expect("server");

    let files = multipart_parts(&request)
        .into_iter()
        .filter(|(headers, _)| headers.contains("name=\"inputfiles\"") && headers.contains("filename=\"kaempferol.ms\""))
        .count();
    assert_eq!(files, 2);
}

// --- Accept header and non-JSON responses (test_api_client.py) ---

#[tokio::test]
async fn accept_header_never_prefers_the_error_media_type() {
    let (api, server) = serve_once(200, "application/csv", "relativeIndex\tid\n0\t1\n").await;
    api.projects_api().get_canopus_npc_data("p", 1).await.expect("NPC data");
    let request = server.await.expect("server");

    assert!(request.line.starts_with("GET /api/projects/p/npc-data"), "{}", request.line);
    let accept = request.headers.get("accept").map(String::as_str).unwrap_or_default();
    assert!(!accept.contains("problem+json"), "asks for the error media type: {accept}");
}

#[tokio::test]
async fn csv_responses_are_returned_as_text() {
    let csv = "relativeIndex\tid\n0\t1\n";
    let (api, server) = serve_once(200, "application/csv", csv).await;
    let response = api.projects_api().get_finger_id_data("p", 1).await.expect("CSV response");
    server.await.expect("server");
    assert_eq!(response, csv);
}

#[tokio::test]
async fn text_responses_are_returned_as_text() {
    let url = "https://portal.example/register/";
    let (api, server) = serve_once(200, "text/plain;charset=UTF-8", url).await;
    let response = api.login_and_account_api().get_sign_up_url().await.expect("text response");
    server.await.expect("server");
    assert_eq!(response, url);
}

// --- error handling (test_serialization.R) ---

#[tokio::test]
async fn a_server_error_is_reported_with_its_status() {
    let (api, server) = serve_once(500, "application/json", r#"{"title":"Internal Server Error","status":500}"#).await;
    let error = api.info_api().get_info(None, None).await.expect_err("500 has to be an error");
    server.await.expect("server");
    match error {
        Error::ResponseError(response) => assert_eq!(response.status.as_u16(), 500),
        other => panic!("unexpected error {other:?}"),
    }
}

#[tokio::test]
async fn a_client_error_keeps_its_status_code() {
    let (api, server) = serve_once(404, "application/json", r#"{"status":404}"#).await;
    let error = api.info_api().get_info(None, None).await.expect_err("404 has to be an error");
    server.await.expect("server");
    match error {
        Error::ResponseError(response) => {
            assert_eq!(response.status.as_u16(), 404);
            assert_eq!(response.content, r#"{"status":404}"#);
        }
        other => panic!("unexpected error {other:?}"),
    }
}

// --- deserialization (test_serialization.R) ---

#[test]
fn nested_model_arrays_are_deserialised() {
    let json = r#"[{"inchiKey":"XYNPYHXGMWJBLV","structureName":"Tomatidin","rank":1,
        "dbLinks":[{"name":"PUBCHEM","id":"154586107"},{"name":"PUBCHEM","id":"42628987"}]},
        {"inchiKey":"AAAAAAAAAAAAAA","structureName":"Second","rank":2,"dbLinks":[{"name":"CHEBI","id":"1234"}]}]"#;
    let candidates: Vec<StructureCandidateFormula> = serde_json::from_str(json).expect("deserialize");

    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0].structure_name.clone().flatten().as_deref(), Some("Tomatidin"));
    let links = candidates[0].db_links.clone().flatten().expect("db links");
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].name, "PUBCHEM");
    assert_eq!(links[0].id.as_deref(), Some("154586107"));
    let links = candidates[1].db_links.clone().flatten().expect("db links");
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].name, "CHEBI");
}

#[test]
fn a_single_nested_model_is_deserialised() {
    let json = r#"{"precursorMz":1.23,"cosineQuery":false,"peaks":[{"mz":1.23,"intensity":4.56},{"mz":2.34,"intensity":5.67}]}"#;
    let spectrum: BasicSpectrum = serde_json::from_str(json).expect("deserialize");

    assert_eq!(spectrum.peaks.len(), 2);
    assert_eq!(spectrum.peaks[1].mz, Some(2.34));
}

#[test]
fn null_and_absent_fields_are_distinguished() {
    let absent: StructureCandidateFormula = serde_json::from_str("{}").expect("deserialize");
    let null: StructureCandidateFormula = serde_json::from_str(r#"{"structureName":null}"#).expect("deserialize");
    assert_eq!(absent.structure_name, None);
    assert_eq!(null.structure_name, Some(None));
}

// --- non-finite floats, which SIRIUS sends as strings (e.g. in stored job configs) ---

#[test]
fn nan_and_infinity_strings_are_read_as_floats() {
    let thresholds: ZodiacEdgeFilterThresholds =
        serde_json::from_str(r#"{"thresholdFilter":"NaN","minLocalCandidates":1}"#).expect("deserialize");
    assert!(thresholds.threshold_filter.is_some_and(f64::is_nan));

    let search: SpectralLibrarySearch =
        serde_json::from_str(r#"{"minSimilarity":"-Infinity","minSimilarityAnalogue":null}"#).expect("deserialize");
    assert_eq!(search.min_similarity, Some(Some(f32::NEG_INFINITY)));
    assert_eq!(search.min_similarity_analogue, Some(None));
}

#[test]
fn finite_and_absent_floats_are_unchanged() {
    let search: SpectralLibrarySearch = serde_json::from_str(r#"{"minSimilarity":0.7}"#).expect("deserialize");
    assert_eq!(search.min_similarity, Some(Some(0.7)));
    assert_eq!(search.min_similarity_analogue, None);
    assert_eq!(serde_json::to_value(&search).expect("serialize"), json!({"minSimilarity": 0.7f32}));

    let thresholds: ZodiacEdgeFilterThresholds = serde_json::from_str("{}").expect("deserialize");
    assert_eq!(thresholds.threshold_filter, None);
}

#[test]
fn non_finite_floats_are_written_as_sirius_reads_them() {
    let mut thresholds = ZodiacEdgeFilterThresholds::new();
    thresholds.threshold_filter = Some(f64::NAN);
    assert_eq!(serde_json::to_value(&thresholds).expect("serialize"), json!({"thresholdFilter": "NaN"}));

    let mut search = SpectralLibrarySearch::new();
    search.min_similarity = Some(Some(f32::INFINITY));
    search.min_similarity_analogue = Some(None);
    assert_eq!(
        serde_json::to_value(&search).expect("serialize"),
        json!({"minSimilarity": "Infinity", "minSimilarityAnalogue": null})
    );
}

#[test]
fn other_strings_are_rejected() {
    let result = serde_json::from_str::<ZodiacEdgeFilterThresholds>(r#"{"thresholdFilter":"abc"}"#);
    assert!(result.is_err());
}
