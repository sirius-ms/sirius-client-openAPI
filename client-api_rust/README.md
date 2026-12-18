# sirius-client (Rust)
REST API client for SIRIUS, which provides the full functionality of SIRIUS and its web services as a background service.
The crate contains the generated endpoint bindings plus `SiriusSDK`, which starts, attaches to and shuts down a local SIRIUS.

- To the [getting started guide](#getting-started)
- To the [fine-grained documentation](#documentation-for-api-endpoints)
- To the [tests](generated/tests/)

## Installation & Usage

The crate is not yet published on crates.io. Add it as a git dependency to your `Cargo.toml`.
Cargo finds the crate in the `client-api_rust/generated` folder of this repository by its name.
The API calls are `async`, so you also need an async runtime such as [tokio](https://tokio.rs/).

#### Specific Version
Replace `0.0+sirius0.0.0` with a release tag of this repository:
```toml
[dependencies]
sirius-client = { git = "https://github.com/sirius-ms/sirius-client-openAPI", tag = "0.0+sirius0.0.0" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

#### Latest (unstable) Version
```toml
[dependencies]
sirius-client = { git = "https://github.com/sirius-ms/sirius-client-openAPI" }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

TLS uses `native-tls` by default. To use `rustls` instead, disable the default features:
```toml
sirius-client = { git = "https://github.com/sirius-ms/sirius-client-openAPI", default-features = false, features = ["rustls"] }
```

## Getting Started

### Local Endpoint

NOTE: the SIRIUS REST service automatically allocates a random available port on your machine.
`SiriusSDK` reads this port **automatically** from the files SIRIUS writes to `~/.sirius`, but you can set a port manually to make sure.

If SIRIUS is in your `PATH` or the `SIRIUS_EXE` environment variable points to the SIRIUS executable, you can simply use:

```rust
use sirius_client::{Api, SiriusSDK};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut sdk = SiriusSDK::new();
    // Attaches to a running SIRIUS, or starts a new one (Some(true) = headless).
    let api = sdk.attach_or_start(Some(true)).await?;

    println!("{:?}", api.jobs_api().get_default_job_config(None, None, None).await?);
    println!("{:?}", api.projects_api().get_projects().await?);

    // Optional
    sdk.shutdown().await?;
    Ok(())
}
```

The endpoint groups (`projects_api()`, `features_api()`, `jobs_api()`, ...) are methods of the `sirius_client::Api` trait, so keep it in scope with `use sirius_client::Api`.

If SIRIUS is **not** in your `PATH`, pass the executable (and optionally a fixed port, a project space or headless mode) via `StartOptions`:

```rust
use sirius_client::{SiriusSDK, StartOptions};

let mut sdk = SiriusSDK::new();
let api = sdk
    .start(StartOptions {
        sirius_path: Some("your/path/to/sirius".into()),
        port: Some(8080),
        ..StartOptions::default()
    })
    .await?;
```

You can also attach to a running SIRIUS instance, by major version, by port, or to the newest one found.
`attach` returns `Ok(None)` if no reachable SIRIUS was found:

```rust
let mut sdk = SiriusSDK::new();
let api = sdk.attach(Some("6"), None).await?.expect("no running SIRIUS 6 found");
```

### Remote Endpoint

To connect to a SIRIUS running elsewhere, replace address and port:

```rust
let mut sdk = SiriusSDK::new();
let api = sdk.connect("http://localhost:8080");
```

### Login

Most endpoints need a logged in SIRIUS account:

```rust
use sirius_client::models::AccountCredentials;

let mut credentials = AccountCredentials::new();
credentials.username = Some(Some("your@mail.com".to_owned()));
credentials.password = Some(Some("your password".to_owned()));
// true = accept the terms of service
api.login_and_account_api().login(true, credentials, None, None).await?;
```

### Running a job

`SiriusApi::wait_for_job_completion` polls a job every second until it is done, failed or canceled (or until the optional timeout elapses):

```rust
use std::time::Duration;
use sirius_client::models::JobOptField;

let project_id = "my_project";
api.projects_api().create_project(project_id, Some("/path/to/my_project.sirius"), None).await?;
api.projects_api()
    .import_preprocessed_data(project_id, vec!["/path/to/Kaempferol.ms".into()], None, None)
    .await?;

// default configuration: run the default tools on all features
let submission = api.jobs_api().get_default_job_config(None, None, None).await?;
let job = api.jobs_api().start_job(project_id, submission, Some(vec![JobOptField::Progress])).await?;
let job = api
    .wait_for_job_completion(project_id, &job.id.expect("job id"), Some(Duration::from_secs(3600)))
    .await?;
println!("{:?}", job.progress);

let features = api.features_api().get_aligned_features(project_id, None, None).await?;
```

### SiriusSDK and SiriusApi

For more niche functionality (`restart`, `reconnect`, error types), see [sirius_sdk.rs](sirius_sdk.rs) and [sirius_api.rs](sirius_api.rs).
These two files are written by hand. Everything in `generated/` except `generated/tests/` is regenerated by [generate.sh](generate.sh) on every update.

## Testing

The [tests](generated/tests/) mirror the Python and R test suites, one file per API (`projects_api.rs`, `features_api.rs`, ...), plus:
- [`api_client.rs`](generated/tests/api_client.rs): request serialization, response and error handling against a local fake server; needs no SIRIUS
- [`acceptance.rs`](generated/tests/acceptance.rs): a short formula identification run
- [`sirius_integration.rs`](generated/tests/sirius_integration.rs): an end-to-end run, which starts SIRIUS from `SIRIUS_EXE` or `PATH` itself unless `SIRIUS_PORT` is set

The per-API tests attach to a running SIRIUS on `localhost:$SIRIUS_PORT` (default 8080) and log in with `SIRIUS_USER` and `SIRIUS_PW` if it is not logged in yet.
The features and projects tests need the [tomato example project](https://github.com/sirius-ms/sirius-client-openAPI/releases/download/tomato_small_projectspace/tomato_small.sirius) in `.updater/clientTests/Data` (it is stored in Git LFS), or its location in `TOMATO_SMALL_SIRIUS`; they work on a copy of it in the temporary directory `sirius-rust-tests`.

```shell
cd client-api_rust/generated
cargo test --test api_client
SIRIUS_PORT=8080 SIRIUS_USER=... SIRIUS_PW=... cargo test -- --nocapture
```

## Documentation for API Endpoints
Please click [here](generated/README.md#documentation-for-api-endpoints)

## Documentation For Models
Please click [here](generated/README.md#documentation-for-models)
