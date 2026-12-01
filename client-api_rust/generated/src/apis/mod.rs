use std::error;
use std::fmt;

#[derive(Debug, Clone)]
pub struct ResponseContent<T> {
    pub status: reqwest::StatusCode,
    pub content: String,
    pub entity: Option<T>,
}

#[derive(Debug)]
pub enum Error<T> {
    Reqwest(reqwest::Error),
    Serde(serde_json::Error),
    Io(std::io::Error),
    ResponseError(ResponseContent<T>),
}

impl <T> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (module, e) = match self {
            Error::Reqwest(e) => ("reqwest", e.to_string()),
            Error::Serde(e) => ("serde", e.to_string()),
            Error::Io(e) => ("IO", e.to_string()),
            Error::ResponseError(e) => ("response", format!("status code {}", e.status)),
        };
        write!(f, "error in {}: {}", module, e)
    }
}

impl <T: fmt::Debug> error::Error for Error<T> {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(match self {
            Error::Reqwest(e) => e,
            Error::Serde(e) => e,
            Error::Io(e) => e,
            Error::ResponseError(_) => return None,
        })
    }
}

impl <T> From<reqwest::Error> for Error<T> {
    fn from(e: reqwest::Error) -> Self {
        Error::Reqwest(e)
    }
}

impl <T> From<serde_json::Error> for Error<T> {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(e)
    }
}

impl <T> From<std::io::Error> for Error<T> {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub fn urlencode<T: AsRef<str>>(s: T) -> String {
    ::url::form_urlencoded::byte_serialize(s.as_ref().as_bytes()).collect()
}

pub fn parse_deep_object(prefix: &str, value: &serde_json::Value) -> Vec<(String, String)> {
    if let serde_json::Value::Object(object) = value {
        let mut params = vec![];

        for (key, value) in object {
            match value {
                serde_json::Value::Object(_) => params.append(&mut parse_deep_object(
                    &format!("{}[{}]", prefix, key),
                    value,
                )),
                serde_json::Value::Array(array) => {
                    for (i, value) in array.iter().enumerate() {
                        params.append(&mut parse_deep_object(
                            &format!("{}[{}][{}]", prefix, key, i),
                            value,
                        ));
                    }
                },
                serde_json::Value::String(s) => params.push((format!("{}[{}]", prefix, key), s.clone())),
                _ => params.push((format!("{}[{}]", prefix, key), value.to_string())),
            }
        }

        return params;
    }

    unimplemented!("Only objects are supported with style=deepObject")
}

/// Internal use only
/// A content type supported by this client.
#[allow(dead_code)]
enum ContentType {
    Json,
    Text,
    Unsupported(String)
}

impl From<&str> for ContentType {
    fn from(content_type: &str) -> Self {
        if content_type.starts_with("application") && content_type.contains("json") {
            return Self::Json;
        } else if content_type.starts_with("text/plain") {
            return Self::Text;
        } else {
            return Self::Unsupported(content_type.to_string());
        }
    }
}

pub mod actuator_api;
pub mod compounds_api;
pub mod features_api;
pub mod gui_api;
pub mod info_api;
pub mod jobs_api;
pub mod login_and_account_api;
pub mod projects_api;
pub mod runs_api;
pub mod searchable_databases_api;

pub mod configuration;

use std::sync::Arc;

pub trait Api {
    fn actuator_api(&self) -> &dyn actuator_api::ActuatorApi;
    fn compounds_api(&self) -> &dyn compounds_api::CompoundsApi;
    fn features_api(&self) -> &dyn features_api::FeaturesApi;
    fn gui_api(&self) -> &dyn gui_api::GuiApi;
    fn info_api(&self) -> &dyn info_api::InfoApi;
    fn jobs_api(&self) -> &dyn jobs_api::JobsApi;
    fn login_and_account_api(&self) -> &dyn login_and_account_api::LoginAndAccountApi;
    fn projects_api(&self) -> &dyn projects_api::ProjectsApi;
    fn runs_api(&self) -> &dyn runs_api::RunsApi;
    fn searchable_databases_api(&self) -> &dyn searchable_databases_api::SearchableDatabasesApi;
}

pub struct ApiClient {
    actuator_api: Box<dyn actuator_api::ActuatorApi>,
    compounds_api: Box<dyn compounds_api::CompoundsApi>,
    features_api: Box<dyn features_api::FeaturesApi>,
    gui_api: Box<dyn gui_api::GuiApi>,
    info_api: Box<dyn info_api::InfoApi>,
    jobs_api: Box<dyn jobs_api::JobsApi>,
    login_and_account_api: Box<dyn login_and_account_api::LoginAndAccountApi>,
    projects_api: Box<dyn projects_api::ProjectsApi>,
    runs_api: Box<dyn runs_api::RunsApi>,
    searchable_databases_api: Box<dyn searchable_databases_api::SearchableDatabasesApi>,
}

impl ApiClient {
    pub fn new(configuration: Arc<configuration::Configuration>) -> Self {
        Self {
            actuator_api: Box::new(actuator_api::ActuatorApiClient::new(configuration.clone())),
            compounds_api: Box::new(compounds_api::CompoundsApiClient::new(configuration.clone())),
            features_api: Box::new(features_api::FeaturesApiClient::new(configuration.clone())),
            gui_api: Box::new(gui_api::GuiApiClient::new(configuration.clone())),
            info_api: Box::new(info_api::InfoApiClient::new(configuration.clone())),
            jobs_api: Box::new(jobs_api::JobsApiClient::new(configuration.clone())),
            login_and_account_api: Box::new(login_and_account_api::LoginAndAccountApiClient::new(configuration.clone())),
            projects_api: Box::new(projects_api::ProjectsApiClient::new(configuration.clone())),
            runs_api: Box::new(runs_api::RunsApiClient::new(configuration.clone())),
            searchable_databases_api: Box::new(searchable_databases_api::SearchableDatabasesApiClient::new(configuration.clone())),
        }
    }
}

impl Api for ApiClient {
    fn actuator_api(&self) -> &dyn actuator_api::ActuatorApi {
        self.actuator_api.as_ref()
    }
    fn compounds_api(&self) -> &dyn compounds_api::CompoundsApi {
        self.compounds_api.as_ref()
    }
    fn features_api(&self) -> &dyn features_api::FeaturesApi {
        self.features_api.as_ref()
    }
    fn gui_api(&self) -> &dyn gui_api::GuiApi {
        self.gui_api.as_ref()
    }
    fn info_api(&self) -> &dyn info_api::InfoApi {
        self.info_api.as_ref()
    }
    fn jobs_api(&self) -> &dyn jobs_api::JobsApi {
        self.jobs_api.as_ref()
    }
    fn login_and_account_api(&self) -> &dyn login_and_account_api::LoginAndAccountApi {
        self.login_and_account_api.as_ref()
    }
    fn projects_api(&self) -> &dyn projects_api::ProjectsApi {
        self.projects_api.as_ref()
    }
    fn runs_api(&self) -> &dyn runs_api::RunsApi {
        self.runs_api.as_ref()
    }
    fn searchable_databases_api(&self) -> &dyn searchable_databases_api::SearchableDatabasesApi {
        self.searchable_databases_api.as_ref()
    }
}


