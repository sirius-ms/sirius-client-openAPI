#!/usr/bin/env bash
# Generate and post-process the Rust SIRIUS client. Run from the repository root.
set -euo pipefail
packageVersion=$(cat .updater/api/packageVersion.txt)
rm -rf client-api_rust/generated/src client-api_rust/generated/docs
openapi-generator generate -i .updater/api/api-docs-enums.json -c .updater/config/Rust/config.json \
  -g rust -o client-api_rust/generated --additional-properties=packageVersion="$packageVersion"
# Generator bug: multipart object params are emitted as models::models::X
grep -rl 'models::models::' client-api_rust/generated/src | xargs sed -i.bak 's/models::models::/models::/g'
find client-api_rust/generated/src -name '*.bak' -delete
# Generator bug: required object form parts use to_string(); spec encodes them as application/json parts
sed -i.bak 's/multipart_form = multipart_form.text("parameters", p_form_parameters.to_string());/multipart_form = multipart_form.part("parameters", reqwest::multipart::Part::text(serde_json::to_string(\&p_form_parameters)?).mime_str("application\/json")?);/' \
  client-api_rust/generated/src/apis/projects_api.rs
find client-api_rust/generated/src -name '*.bak' -delete
# Custom components that cannot be generated
cp client-api_rust/sirius_sdk.rs client-api_rust/generated/src/sirius_sdk.rs
printf '\n// SDK\npub mod sirius_sdk;\npub use sirius_sdk::{SdkError, SiriusSdk, StartOptions};\n' >> client-api_rust/generated/src/lib.rs
# SiriusSdk polls with tokio::time
sed -i.bak 's/^tokio = { version = "\(.*\)", features = \["fs"\] }/tokio = { version = "\1", features = ["fs", "time"] }/' client-api_rust/generated/Cargo.toml
rm -f client-api_rust/generated/Cargo.toml.bak
grep -q 'features = \["fs", "time"\]' client-api_rust/generated/Cargo.toml
