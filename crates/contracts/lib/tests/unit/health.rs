//! The answer of `/health`.

use dizge_contracts_lib::{
    CheckReport, HealthReport, HealthReportEnvironment, HealthScope, HealthStatus,
};
use serde_json::{Value, json};

/// A service that goes on without its `resize-queue`, so it is `degraded` and not `unhealthy`.
fn example() -> Value {
    json!({
        "status": "degraded",
        "service": "images",
        "version": "1.4.0",
        "commit": null,
        "environment": "production",
        "instanceId": "images-7d9f-x2k",
        "timestamp": "2026-12-31T10:00:00.113Z",
        "totalDurationMs": 21,
        "checks": [
            {
                "name": "postgres",
                "scope": "shared",
                "required": true,
                "status": "healthy",
                "description": null,
                "durationMs": 20,
                "data": null,
            },
            {
                "name": "resize-queue",
                "scope": "instance",
                "required": false,
                "status": "unhealthy",
                "description": "timeout",
                "durationMs": 21,
                "data": { "waiting": 12 },
            },
        ],
    })
}

/// The example with another value in the place, such as `/checks/0/name`.
fn example_with(place: &str, value: Value) -> Value {
    let mut report = example();
    *report.pointer_mut(place).expect("the example has it") = value;
    report
}

fn read(report: &Value) -> Result<HealthReport, String> {
    serde_json::from_str(&report.to_string()).map_err(|error| error.to_string())
}

#[test]
fn a_report_is_written_as_it_was_read() {
    for report in [
        example(),
        example_with("/checks", json!([])),
        example_with("/commit", json!("4f2a91c")),
        example_with("/checks/0/description", json!("slow")),
        example_with("/checks/0/data", json!({ "connections": { "open": 3 } })),
    ] {
        assert_eq!(read(&report).map(|read| json!(read)), Ok(report));
    }
}

#[test]
fn a_service_fills_the_fields_itself() {
    let scope = HealthScope::Shared;
    let status = HealthStatus::Healthy;
    let postgres = CheckReport {
        name: "postgres".to_owned(),
        scope,
        required: true,
        status,
        description: None,
        duration_ms: 20,
        data: None,
    };

    let report = read(&example()).expect("the example is fine");
    assert_eq!(report.environment, HealthReportEnvironment::Production);
    assert_eq!(report.checks[0], postgres.clone());
    assert_ne!(report.checks[1], postgres);
    // Both were copied into the report of the check.
    assert_eq!((postgres.scope, postgres.status), (scope, status));
}

#[test]
fn a_report_that_breaks_a_rule_is_refused() {
    for (place, value, problem) in [
        (
            "/checks/0/name",
            json!("Redis_Cache"),
            "/name: WRONG_FORM: has the wrong form: small letters, digits and hyphens",
        ),
        (
            "/checks/0/durationMs",
            json!(-1),
            "/durationMs: TOO_SMALL: may not be less than 0",
        ),
        (
            "/totalDurationMs",
            json!(-1),
            "/totalDurationMs: TOO_SMALL: may not be less than 0",
        ),
        (
            "/checks/0/data",
            json!(12),
            "invalid type: integer `12`, expected a map",
        ),
        ("/status", json!("Healthy"), "unknown variant `Healthy`"),
        (
            "/checks/0/scope",
            json!("global"),
            "unknown variant `global`",
        ),
        ("/environment", json!("prod"), "unknown variant `prod`"),
        (
            "/service",
            json!(""),
            "/service: NOT_BLANK: may not be blank",
        ),
        (
            "/version",
            json!(" "),
            "/version: NOT_BLANK: may not be blank",
        ),
        (
            "/instanceId",
            json!(""),
            "/instanceId: NOT_BLANK: may not be blank",
        ),
        (
            "/timestamp",
            json!("2026-12-31 10:00"),
            "/timestamp: WRONG_FORM: is not a timestamp",
        ),
    ] {
        let refusal = read(&example_with(place, value)).expect_err(place);
        assert!(refusal.starts_with(problem), "{place}: {refusal}");
    }
}

#[test]
fn a_field_is_neither_missing_nor_unknown() {
    let mut without_commit = example();
    let fields = without_commit.as_object_mut().expect("an object");
    fields.remove("commit").expect("the field was there");
    let refusal = read(&without_commit).expect_err("the commit is missing");
    assert!(refusal.starts_with("missing field `commit`"), "{refusal}");

    let mut with_class = example();
    with_class["checks"][0]["class"] = json!("A");
    let refusal = read(&with_class).expect_err("there is no class");
    assert!(refusal.starts_with("unknown field `class`"), "{refusal}");
}
