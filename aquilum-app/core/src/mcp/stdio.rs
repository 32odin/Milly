use serde_json::Value;
use std::io::{BufRead, Write};
use std::path::Path;

struct Endpoint {
    port: u16,
    token: String,
}

/// Relays MCP messages between stdin/stdout and the running app. `app_identifier` names the app
/// data folder whose `settings.json` holds the MCP port and encrypted `mcp-token.json` the token.
pub fn run_stdio_bridge(app_identifier: &str) -> i32 {
    let executable = std::env::current_exe().ok();
    let data_dir = crate::paths::resolve_data_dir(app_identifier, None, executable.as_deref());
    run_bridge(data_dir.as_deref())
}

/// Same relay for an explicit data directory (for example a named profile).
pub fn run_stdio_bridge_at(data_dir: &Path) -> i32 {
    run_bridge(Some(data_dir))
}

fn run_bridge(data_dir: Option<&Path>) -> i32 {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let message = line.trim();
        if message.is_empty() {
            continue;
        }
        if let Some(response) = forward(message, data_dir) {
            if writeln!(stdout, "{response}").is_err() || stdout.flush().is_err() {
                return 1;
            }
        }
    }
    0
}

fn forward(message: &str, data_dir: Option<&Path>) -> Option<String> {
    let Some(endpoint) = endpoint(data_dir) else {
        return transport_error(message, "не найдены настройки MCP");
    };
    let response = ureq::post(&format!("http://127.0.0.1:{}/mcp", endpoint.port))
        .set("Authorization", &format!("Bearer {}", endpoint.token))
        .set("Content-Type", "application/json")
        .send_string(message);

    match response {
        Ok(response) if response.status() == 202 => None,
        Ok(response) => response
            .into_string()
            .ok()
            .filter(|body| !body.trim().is_empty()),
        Err(ureq::Error::Status(status, _)) => {
            transport_error(message, &format!("сервер ответил {status}"))
        }
        Err(error) => transport_error(
            message,
            &format!("приложение Milly не запущено или MCP выключен ({error})"),
        ),
    }
}

fn transport_error(message: &str, reason: &str) -> Option<String> {
    let id = serde_json::from_str::<Value>(message)
        .ok()
        .and_then(|value| value.get("id").cloned())
        .filter(|id| !id.is_null())?;
    Some(
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32000, "message": format!("Milly MCP: {reason}") },
        })
        .to_string(),
    )
}

fn endpoint(data_dir: Option<&Path>) -> Option<Endpoint> {
    let from_env = (
        std::env::var("AQUILUM_MCP_PORT")
            .ok()
            .and_then(|value| value.parse::<u16>().ok()),
        std::env::var("AQUILUM_MCP_TOKEN").ok(),
    );
    if let (Some(port), Some(token)) = from_env {
        return Some(Endpoint { port, token });
    }
    endpoint_from_dir(data_dir?)
}

fn endpoint_from_dir(data_dir: &Path) -> Option<Endpoint> {
    let settings = std::fs::read_to_string(data_dir.join("settings.json")).ok()?;
    let mcp = serde_json::from_str::<Value>(&settings).ok()?.get("mcp")?.clone();
    let port = u16::try_from(mcp.get("port").and_then(Value::as_u64)?).ok()?;
    let legacy = mcp
        .get("token")
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty())
        .map(str::to_owned);
    let token = legacy.or_else(|| read_sealed_token(data_dir))?;
    Some(Endpoint { port, token })
}

fn read_sealed_token(data_dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(data_dir.join("mcp-token.json")).ok()?;
    let bytes = milly_secrets::open_with_platform_key(data_dir, &text).ok()?;
    String::from_utf8(bytes).ok().filter(|token| !token.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_reads_the_port_and_token_from_the_profile_data_dir() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("settings.json"),
            r#"{"mcp":{"port":9876,"token":"secret-token"}}"#,
        )
        .unwrap();
        let endpoint = endpoint_from_dir(dir.path()).expect("endpoint from settings");
        assert_eq!(endpoint.port, 9876);
        assert_eq!(endpoint.token, "secret-token");
        assert!(endpoint_from_dir(&dir.path().join("missing")).is_none());

        let redacted = tempfile::tempdir().unwrap();
        std::fs::write(
            redacted.path().join("settings.json"),
            r#"{"mcp":{"port":9876,"token":""}}"#,
        )
        .unwrap();
        let sealed = milly_secrets::seal_with_platform_key(redacted.path(), b"sealed-token")
            .unwrap();
        std::fs::write(redacted.path().join("mcp-token.json"), sealed).unwrap();
        let endpoint = endpoint_from_dir(redacted.path()).expect("endpoint from sealed token");
        assert_eq!(endpoint.port, 9876);
        assert_eq!(endpoint.token, "sealed-token");
    }
}
