# The health of a service

A service is asked how it is: by the platform that runs it, which may restart it or send it no more
requests, and by people who look for what is broken. The answer is a **health report**. It holds the result
of every **check**, and a check looks at one thing that the service works with, such as its database.

Here a service that stores images can still do so, but nothing resizes them, because its queue does not
answer:

```json
{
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
      "data": null
    },
    {
      "name": "resize-queue",
      "scope": "instance",
      "required": false,
      "status": "unhealthy",
      "description": "timeout",
      "durationMs": 21,
      "data": { "waiting": 12 }
    }
  ]
}
```

No field is ever left out. What is not known, or has nothing to say, is `null`. Only `commit`, `description`
and `data` can be.

## The report

In Rust this is `HealthReport`.

| Field | What it holds |
|---|---|
| `status` | How the service is as a whole, [worked out from the checks](#the-status-of-the-service) |
| `service` | The name of the service |
| `version` | The version that runs |
| `commit` | The commit it was built from, or `null` |
| `environment` | `development`, `test`, `staging` or `production` |
| `instanceId` | Which copy of the service answers, when several run at once |
| `timestamp` | When it answers |
| `totalDurationMs` | How long the answer took, in milliseconds. The checks run at the same time, so this is not the sum of theirs. |
| `checks` | The result of each check. The list is empty for a service that checks nothing. |

## A check

In Rust this is `CheckReport`.

| Field | What it holds |
|---|---|
| `name` | What is checked, in small letters with hyphens, such as `redis-cache` |
| `scope` | [Who has the problem](#what-helps) when the check is unhealthy |
| `required` | Whether the service needs it to do its work |
| `status` | `healthy`: it works. `degraded`: it works, but not as it should. `unhealthy`: it does not work. |
| `description` | A few words for people, or `null`. Whoever may see the report reads them, so no addresses and no secrets. |
| `durationMs` | How long the check took, in milliseconds |
| `data` | Numbers of the check, such as how many messages wait, or `null`. Each check chooses its own names in it. |

## The status of the service

It is the worst status of the checks, with one exception: a check that is not `required` makes the service
`degraded` at most.

| A check is | and `required` is | so the service is at best |
|---|---|---|
| `unhealthy` | `true` | `unhealthy` |
| `unhealthy` | `false` | `degraded` |
| `degraded` | `true` or `false` | `degraded` |

The package does not work this out, and it does not notice a `status` that does not fit the checks. The
service that writes the report has to do it, as [below](#in-rust).

## What helps

`scope` says who has the problem, and so what helps against it:

| `scope` | Who has the problem | What helps |
|---|---|---|
| `process` | This process is broken, for example it hangs | A restart |
| `instance` | Only this copy of the service, for example it has lost its connection | No requests for it until the problem is over |
| `shared` | All copies, because they use the same thing, such as a database | Repairing that thing. A restart does not help, and neither do fewer requests. |

`scope` and `required` do not depend on each other. A database is `shared` whether the service can go on
without it or not.

## In Rust

A service fills a `CheckReport` for each check, and works out its own status from them:

```rust
use dizge_contracts_lib::{CheckReport, HealthScope, HealthStatus};

fn status_of(checks: &[CheckReport]) -> HealthStatus {
    let mut worst = HealthStatus::Healthy;
    for check in checks {
        match check.status {
            HealthStatus::Healthy => {}
            HealthStatus::Unhealthy if check.required => return HealthStatus::Unhealthy,
            HealthStatus::Unhealthy | HealthStatus::Degraded => worst = HealthStatus::Degraded,
        }
    }
    worst
}

fn main() {
    let queue = CheckReport {
        name: "resize-queue".into(),
        scope: HealthScope::Instance,
        required: false,
        status: HealthStatus::Unhealthy,
        description: Some("timeout".into()),
        duration_ms: 21,
        data: None,
    };
    assert_eq!(status_of(&[queue.clone()]), HealthStatus::Degraded);

    let needed = CheckReport { required: true, ..queue };
    assert_eq!(status_of(&[needed]), HealthStatus::Unhealthy);
}
```

The type of `environment` is `HealthReportEnvironment`. Reading, writing and the errors are the same for all
contracts, see [Use a contract in Rust](../../use-in-rust.md#read-and-write).

## What the contract leaves open

It describes the JSON at `/health`, and nothing around it. Which HTTP status comes with a report that is
`unhealthy` is up to the service.

---

The YAML of it: [HealthReport.yaml](../../../contracts/lib/health/types/HealthReport.yaml) and
[CheckReport.yaml](../../../contracts/lib/health/types/CheckReport.yaml).

Back to [the contract `lib`](README.md)
