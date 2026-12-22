//! Turso over HTTPS ("SQL over HTTP", `POST /v2/pipeline`): one request per transaction.

use super::remote::{Remote, RemoteError, Rows, Stmt, Val};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

pub struct HttpRemote {
    agent: ureq::Agent,
    endpoint: String,
    auth: String,
}

impl HttpRemote {
    /// `host` is the bare host name of the database.
    pub fn new(host: &str, key: &str) -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let agent = ureq::Agent::config_builder()
            .https_only(true)
            .tls_config(tls)
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_connect(Some(Duration::from_secs(6)))
            .timeout_resolve(Some(Duration::from_secs(6)))
            .timeout_global(Some(Duration::from_secs(45)))
            .build()
            .new_agent();
        Self {
            agent,
            endpoint: format!("https://{host}/v2/pipeline"),
            auth: format!("Bearer {key}"),
        }
    }
}

/// `BEGIN`, the statements (each only if the previous one worked), `COMMIT`, or `ROLLBACK`.
fn request(write: bool, stmts: &[Stmt]) -> Value {
    let step = |i: usize, sql: &str, args: Value| {
        let mut v = json!({ "stmt": { "sql": sql, "args": args, "want_rows": true } });
        if i > 0 {
            v["condition"] = json!({ "type": "ok", "step": i - 1 });
        }
        v
    };
    let mut steps = vec![step(
        0,
        if write { "BEGIN IMMEDIATE" } else { "BEGIN" },
        json!([]),
    )];
    for (i, s) in stmts.iter().enumerate() {
        steps.push(step(i + 1, &s.sql, json!(s.args)));
    }
    let commit = steps.len();
    steps.push(step(commit, "COMMIT", json!([])));
    steps.push(json!({
        "condition": { "type": "not", "cond": { "type": "ok", "step": commit } },
        "stmt": { "sql": "ROLLBACK" },
    }));
    json!({ "requests": [{ "type": "batch", "batch": { "steps": steps } }, { "type": "close" }] })
}

#[derive(Deserialize)]
struct Response {
    results: Vec<Outcome>,
}
#[derive(Deserialize)]
struct Outcome {
    response: Option<Inner>,
    error: Option<SqlError>,
}
#[derive(Deserialize)]
struct Inner {
    result: Option<Batch>,
}
#[derive(Deserialize)]
struct Batch {
    step_results: Vec<Option<StepRows>>,
    step_errors: Vec<Option<SqlError>>,
}
#[derive(Deserialize)]
struct StepRows {
    cols: Vec<Col>,
    rows: Vec<Vec<Val>>,
}
#[derive(Deserialize)]
struct Col {
    name: Option<String>,
}
#[derive(Deserialize)]
struct SqlError {
    message: String,
}

fn parse(body: &str, count: usize) -> Result<Vec<Rows>, RemoteError> {
    // A reply that cannot be read says nothing about what was applied.
    let response: Response = serde_json::from_str(body).map_err(|_| RemoteError::Interrupted)?;
    let first = response
        .results
        .into_iter()
        .next()
        .ok_or(RemoteError::Interrupted)?;
    if let Some(e) = first.error {
        return Err(RemoteError::Failed {
            index: None,
            message: e.message,
        });
    }
    let batch = first
        .response
        .and_then(|r| r.result)
        .ok_or(RemoteError::Interrupted)?;
    if let Some((step, e)) = batch
        .step_errors
        .into_iter()
        .enumerate()
        .find_map(|(i, e)| e.map(|e| (i, e)))
    {
        return Err(RemoteError::Failed {
            index: step.checked_sub(1).filter(|i| *i < count),
            message: e.message,
        });
    }
    // Every step up to COMMIT must have answered.
    let done: Vec<StepRows> = batch
        .step_results
        .into_iter()
        .take(count + 2)
        .flatten()
        .collect();
    if done.len() != count + 2 {
        return Err(RemoteError::Interrupted);
    }
    Ok(done
        .into_iter()
        .skip(1)
        .take(count)
        .map(|r| Rows {
            cols: r
                .cols
                .into_iter()
                .map(|c| c.name.unwrap_or_default())
                .collect(),
            rows: r.rows,
        })
        .collect())
}

/// Only errors that happen before anything is sent count as offline.
fn transport(e: ureq::Error) -> RemoteError {
    use std::io::ErrorKind as K;
    /// Windows socket errors: network or host unreachable, refused, and the name lookup failures
    /// (no internet), which have no `ErrorKind` of their own.
    const BEFORE_SENDING: &[i32] = &[10050, 10051, 10061, 10065, 11001, 11002, 11003, 11004];
    let offline = match &e {
        ureq::Error::HostNotFound
        | ureq::Error::ConnectionFailed
        | ureq::Error::Tls(_)
        | ureq::Error::NativeTls(_)
        | ureq::Error::Timeout(ureq::Timeout::Resolve | ureq::Timeout::Connect) => true,
        ureq::Error::Io(io) => {
            io.raw_os_error()
                .is_some_and(|c| BEFORE_SENDING.contains(&c))
                || matches!(
                    io.kind(),
                    K::ConnectionRefused | K::HostUnreachable | K::NetworkUnreachable
                )
        }
        _ => false,
    };
    if offline {
        RemoteError::Offline
    } else {
        RemoteError::Interrupted
    }
}

impl Remote for HttpRemote {
    fn batch(&self, write: bool, stmts: &[Stmt]) -> Result<Vec<Rows>, RemoteError> {
        let body = request(write, stmts).to_string();
        let mut reply = self
            .agent
            .post(&self.endpoint)
            .header("Authorization", &self.auth)
            .header("Content-Type", "application/json")
            .send(&body)
            .map_err(transport)?;
        let status = reply.status().as_u16();
        let text = reply
            .body_mut()
            .with_config()
            .limit(64 * 1024 * 1024)
            .read_to_string()
            .map_err(|_| RemoteError::Interrupted)?;
        match status {
            200 => parse(&text, stmts.len()),
            401 | 403 => Err(RemoteError::Refused),
            // A key that is not even readable gets a 400.
            400 if text.contains("JWT") => Err(RemoteError::Refused),
            404 | 502 if text.contains("no route") => Err(RemoteError::Unknown),
            400..=499 => Err(RemoteError::Failed {
                index: None,
                message: format!(
                    "HTTP {status}: {}",
                    text.chars().take(200).collect::<String>()
                ),
            }),
            _ => Err(RemoteError::Interrupted),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_statement_waits_for_the_previous_one() {
        let r = request(true, &[Stmt::new("SELECT ?", vec![1.into()])]);
        let steps = r["requests"][0]["batch"]["steps"].as_array().unwrap();
        assert_eq!(steps.len(), 4);
        assert_eq!(steps[0]["stmt"]["sql"], "BEGIN IMMEDIATE");
        assert_eq!(steps[1]["condition"], json!({"type":"ok","step":0}));
        assert_eq!(steps[2]["stmt"]["sql"], "COMMIT");
        assert_eq!(steps[3]["condition"]["cond"]["step"], 2);
    }

    #[test]
    fn reports_which_statement_failed() {
        let body = r#"{"results":[{"type":"ok","response":{"type":"batch","result":{
            "step_results":[{"cols":[],"rows":[]},null,null,{"cols":[],"rows":[]}],
            "step_errors":[null,{"message":"NOT NULL"},null,null]}}}]}"#;
        assert!(matches!(
            parse(body, 1),
            Err(RemoteError::Failed { index: Some(0), .. })
        ));
    }

    #[test]
    fn an_unreadable_reply_is_not_a_success() {
        assert!(matches!(parse("<html>", 1), Err(RemoteError::Interrupted)));
        assert!(matches!(
            parse(r#"{"results":[]}"#, 1),
            Err(RemoteError::Interrupted)
        ));
    }
}
