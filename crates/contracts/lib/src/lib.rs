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
