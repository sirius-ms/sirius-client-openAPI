#!/usr/bin/env bash
# Generate and post-process the Rust SIRIUS client. Run from the repository root.
# OPENAPI_GENERATOR overrides the generator command, e.g. "java -jar openapi-generator-cli-7.27.jar" in CI.
set -euo pipefail
read -r -a generator <<< "${OPENAPI_GENERATOR:-openapi-generator}"
packageVersion=$(cat .updater/api/packageVersion.txt)
out=client-api_rust/generated
rm -rf "$out/src" "$out/docs"
"${generator[@]}" generate -i .updater/api/api-docs-enums.json -c .updater/config/Rust/config.json \
  -g rust -o "$out" --additional-properties=packageVersion="$packageVersion"

# Generator bugs in the reqwest-trait multipart template:
# - object params are typed models::models::X
# - file arrays are read from the undefined camelCase spec name instead of iterating the Vec<PathBuf> param
# - object parts are sent via to_string(), which models do not implement; the spec encodes them as application/json
perl -0777 -pi -e '
  s/models::models::/models::/g;
  s{if let Some\(ref path\) = (\w+) \{\n(\s*)local_var_form = local_var_form\.file\("(\w+)", path\.as_os_str\(\)\)\.await\?;\n(\s*)\}}{
    my ($param, $indent, $field, $close) = ($1, $2, $3, $4);
    $param =~ s/([A-Z])/_\l$1/g;
    "for path in &$param {\n${indent}local_var_form = local_var_form.file(\"$field\", path).await?;\n${close}}"
  }ge;
  s{local_var_form\.text\("(\w+)", (\w+)\.to_string\(\)\)}{local_var_form.part("$1", reqwest::multipart::Part::text(serde_json::to_string(&$2)?).mime_str("application/json")?)}g;
' "$out"/src/apis/*.rs
if grep -rnE 'models::models::|if let Some\(ref path\)|local_var_form\.text\(.*to_string|local_var_form\.(file|part|text)\(""' "$out/src/apis"; then
  echo "multipart patches no longer match the generator output" >&2
  exit 1
fi

# Generator bug: operations returning a plain String only accept text/plain or JSON and reject everything
# else, so the CSV vector definitions (cf-data, npc-data, fingerid-data) fail on their own response.
perl -pi -e '
  s{ContentType::Text => return Err\(.*cannot be converted to `String`.*$}{ContentType::Text => return Ok(local_var_content),};
  s{ContentType::Unsupported\(local_var_unknown_type\) => return Err\(.*cannot be converted to `String`.*$}{ContentType::Unsupported(_) => return Ok(local_var_content),};
' "$out"/src/apis/*.rs
if grep -rn 'cannot be converted to `String`' "$out/src/apis"; then
  echo "String response patch no longer matches the generator output" >&2
  exit 1
fi

# SIRIUS sends non-finite floats as "NaN"/"Infinity" strings (e.g. in stored job configs), which the
# generated models reject: route every float field through the hand-written non_finite module.
perl -0777 -pi -e '
  s{#\[serde\(rename = "([^"]+)", default, with = "::serde_with::rust::double_option", skip_serializing_if = "Option::is_none"\)\](\r?\n\s*pub \w+: Option<Option<f(?:32|64)>>,)}{#[serde(rename = "$1", default, with = "crate::non_finite::double_option", skip_serializing_if = "Option::is_none")]$2}g;
  s{#\[serde\(rename = "([^"]+)", skip_serializing_if = "Option::is_none"\)\](\r?\n\s*pub \w+: Option<f(?:32|64)>,)}{#[serde(rename = "$1", default, with = "crate::non_finite::option", skip_serializing_if = "Option::is_none")]$2}g;
  s{#\[serde\(rename = "([^"]+)"\)\](\r?\n\s*pub \w+: f(?:32|64),)}{#[serde(rename = "$1", with = "crate::non_finite::plain")]$2}g;
' "$out"/src/models/*.rs
patched=$(cat "$out"/src/models/*.rs | grep -c 'crate::non_finite::' || true)
floats=$(cat "$out"/src/models/*.rs | grep -cE 'pub [a-z_0-9]+: (Option<)*f(32|64)>*,' || true)
if [ "$floats" -eq 0 ] || [ "$patched" -ne "$floats" ]; then
  echo "non-finite float patch no longer covers every float field of the models" >&2
  exit 1
fi

# Custom components that cannot be generated
cp client-api_rust/sirius_api.rs "$out/src/sirius_api.rs"
cp client-api_rust/sirius_sdk.rs "$out/src/sirius_sdk.rs"
cp client-api_rust/non_finite.rs "$out/src/non_finite.rs"
cat >> "$out/src/lib.rs" <<'EOF'

// SDK
pub mod non_finite;
pub mod sirius_api;
pub mod sirius_sdk;
pub use apis::Api;
pub use sirius_api::SiriusApi;
#[allow(deprecated)]
pub use sirius_sdk::{SdkError, SiriusSDK, SiriusSdk, StartOptions};
EOF
# SiriusSDK and SiriusApi poll with tokio::time
perl -pi -e 's/^(async-trait = .*)$/$1\ntokio = { version = "^1.46.0", features = ["time"] }/' "$out/Cargo.toml"
grep -q '^tokio = ' "$out/Cargo.toml"
# Integration tests in generated/tests (kept across regeneration) run on the tokio test runtime;
# api_client.rs serves canned responses from a local TCP socket (net, io-util)
printf '\n[dev-dependencies]\ntokio = { version = "^1.46.0", features = ["macros", "rt-multi-thread", "net", "io-util"] }\n' >> "$out/Cargo.toml"

# Package metadata: the generator writes its own authors, the spec's description and "Unlicense"
perl -0777 -pi -e '
  s/^authors = .*\n//m;
  s/^description = .*$/description = "Client for the SIRIUS REST API: generated endpoint bindings plus SiriusSDK to start, attach to and shut down a local SIRIUS"/m;
  s/^# Override this license.*\n//m;
  s{^license = .*$}{license = "Apache-2.0"\nrepository = "https://github.com/sirius-ms/sirius-client-openAPI"\nhomepage = "https://v6.docs.sirius-ms.io/"\nkeywords = ["sirius", "mass-spectrometry", "metabolomics", "openapi"]}m;
' "$out/Cargo.toml"
if grep -nE '^authors|Unlicense|OpenAPI Generator' "$out/Cargo.toml" || ! grep -q '^license = "Apache-2.0"' "$out/Cargo.toml"; then
  echo "Cargo.toml metadata patch no longer matches the generator output" >&2
  exit 1
fi
cp client-api_rust/LICENSE.txt "$out/LICENSE.txt"
