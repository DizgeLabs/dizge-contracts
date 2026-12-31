// Generated from contracts/lib. Do not edit.

//! The JSON that all services of dizge have in common, such as the report of their health.

#![allow(clippy::all, clippy::pedantic, rustdoc::all)]

mod read;

pub use read::schemas;

/// What one check found, such as the one of the database.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct CheckReport {
    pub name: String,
    pub scope: HealthScope,
    /// Whether the service needs what is checked.
    pub required: bool,
    pub status: HealthStatus,
    /// For people. It has no addresses and no secrets.
    pub description: Option<String>,
    #[serde(rename = "durationMs")]
    pub duration_ms: i64,
    /// Numbers of the check, such as how many messages wait.
    pub data: Option<serde_json::Map<String, serde_json::Value>>,
}

/// What to do when the check is unhealthy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum HealthScope {
    /// The process is broken, and a restart helps.
    #[serde(rename = "process")]
    Process,
    /// Only this copy of the service has a problem. It gets no traffic until that is over.
    #[serde(rename = "instance")]
    Instance,
    /// All copies use what is broken, such as a database. Neither a restart nor less traffic helps.
    #[serde(rename = "shared")]
    Shared,
}

/// The answer of `/health`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct HealthReport {
    /// The worst status of the checks. A check that is not required makes it `degraded` at most.
    pub status: HealthStatus,
    /// The name of the service.
    pub service: String,
    /// The version that runs.
    pub version: String,
    /// What the service was built from. Null when that is not known.
    pub commit: Option<String>,
    pub environment: HealthReportEnvironment,
    /// Which copy of the service answers.
    #[serde(rename = "instanceId")]
    pub instance_id: String,
    /// When it answers.
    pub timestamp: String,
    /// How long the answer took. The checks run at the same time, so it is not the sum of theirs.
    #[serde(rename = "totalDurationMs")]
    pub total_duration_ms: i64,
    /// Empty for a service without checks.
    pub checks: Vec<CheckReport>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum HealthReportEnvironment {
    #[serde(rename = "development")]
    Development,
    #[serde(rename = "test")]
    Test,
    #[serde(rename = "staging")]
    Staging,
    #[serde(rename = "production")]
    Production,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub enum HealthStatus {
    /// It works.
    #[serde(rename = "healthy")]
    Healthy,
    /// It works, but not as it should.
    #[serde(rename = "degraded")]
    Degraded,
    /// It does not work.
    #[serde(rename = "unhealthy")]
    Unhealthy,
}

/// The answer to a request for one value.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct DataResponse<T> {
    pub data: T,
}

/// The answer to a request that is refused, or that fails. It follows RFC 9457.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ErrorResponse {
    /// The name of the HTTP status. It is `Not Found` for 404.
    pub title: String,
    /// The HTTP status of the answer.
    pub status: i64,
    /// What went wrong this time. For people.
    pub detail: String,
    pub code: Code,
    /// More about the error. What is in it depends on the code.
    pub context: Option<serde_json::Map<String, serde_json::Value>>,
    /// The fields that the contract does not name.
    #[serde(flatten, serialize_with = "read::rest_of_ErrorResponse")]
    pub rest: serde_json::Map<String, serde_json::Value>,
}

/// The answer to a request for a list. It holds one page of it.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct PagedResponse<T> {
    /// The values on this page.
    pub data: Vec<T>,
    pub page: PageInfo,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct PageInfo {
    /// Which page this is. The first one is 1.
    pub number: i64,
    /// How many values a page has at most.
    pub size: i64,
    /// How many values the whole list has.
    pub total: i64,
    /// How many pages there are. It is 0 when the list is empty.
    #[serde(rename = "totalPages")]
    pub total_pages: i64,
}

/// The `context` of an error with the code `VALIDATION_ERROR`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ValidationFailure {
    /// Every value that is refused.
    #[serde(rename = "fieldErrors")]
    pub field_errors: Vec<FieldError>,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct FieldError {
    /// Which value, such as `body.size` or `query.page`. It is `body` when the body cannot be read.
    pub field: String,
    pub code: Option<Code>,
    /// For people.
    pub message: String,
}

/// For programs. Each service adds its own codes, so one that is not in the list is fine too.
pub type Code = String;

pub mod errors {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ErrorCode {
        pub code: &'static str,
        /// The HTTP status of the answer.
        pub status: u16,
    }

    /// There is no such address.
    pub const NOT_FOUND: ErrorCode = ErrorCode {
        code: "NOT_FOUND",
        status: 404,
    };

    /// The address is there, but not for this method.
    pub const METHOD_NOT_ALLOWED: ErrorCode = ErrorCode {
        code: "METHOD_NOT_ALLOWED",
        status: 405,
    };

    /// The body of the request is larger than allowed.
    pub const BODY_TOO_LARGE: ErrorCode = ErrorCode {
        code: "BODY_TOO_LARGE",
        status: 413,
    };

    /// The body of the request was not sent as JSON.
    pub const UNSUPPORTED_MEDIA_TYPE: ErrorCode = ErrorCode {
        code: "UNSUPPORTED_MEDIA_TYPE",
        status: 415,
    };

    /// A value breaks a rule, or the body cannot be read. The context is a `ValidationFailure`.
    pub const VALIDATION_ERROR: ErrorCode = ErrorCode {
        code: "VALIDATION_ERROR",
        status: 422,
    };

    /// Something unexpected went wrong. The context is always null.
    pub const INTERNAL_ERROR: ErrorCode = ErrorCode {
        code: "INTERNAL_ERROR",
        status: 500,
    };
}
