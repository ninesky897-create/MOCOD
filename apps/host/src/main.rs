use std::io::{self, BufRead, Write};

use mocod_protocol::{MAX_MESSAGE_BYTES, PROTOCOL_VERSION, Request, Response};

fn handle_line(line: &str) -> Result<String, String> {
    if line.len() > MAX_MESSAGE_BYTES {
        return Err("message_too_large".into());
    }

    let request: Request =
        serde_json::from_str(line).map_err(|_| "invalid_json".to_string())?;

    if request.version != PROTOCOL_VERSION {
        return Err("unsupported_protocol_version".into());
    }
    if request.id.is_empty() || request.id.len() > 128 {
        return Err("invalid_request_id".into());
    }
    if request.module.len() > 64 || request.operation.len() > 64 {
        return Err("invalid_operation_name".into());
    }

    // BLOOD worker integration is intentionally not enabled until its
    // compiler/runtime contract has been verified.
    let response = Response::error(request.id, "worker_not_configured");
    serde_json::to_string(&response).map_err(|_| "response_encode_failed".into())
}

fn main() -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::BufWriter::new(io::stdout());

    for line in stdin.lock().lines() {
        let line = line?;
        let output = match handle_line(&line) {
            Ok(value) => value,
            Err(error) => {
                let response = Response::error("unknown", error);
                serde_json::to_string(&response)
                    .unwrap_or_else(|_| "{\"version\":1,\"id\":\"unknown\",\"ok\":false,\"error\":\"response_encode_failed\"}".into())
            }
        };
        writeln!(stdout, "{output}")?;
        stdout.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_json() {
        assert_eq!(handle_line("not-json").unwrap_err(), "invalid_json");
    }

    #[test]
    fn rejects_wrong_protocol_version() {
        let line = r#"{"version":99,"id":"x","module":"search","operation":"rank"}"#;
        assert_eq!(
            handle_line(line).unwrap_err(),
            "unsupported_protocol_version"
        );
    }

    #[test]
    fn valid_request_reports_worker_not_configured() {
        let line = r#"{"version":1,"id":"x","module":"search","operation":"rank"}"#;
        let output = handle_line(line).unwrap();
        assert!(output.contains("worker_not_configured"));
    }
}
