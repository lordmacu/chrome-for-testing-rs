//! End-to-end smoke: download `chrome-headless-shell`, spawn it
//! with a CDP port, connect via `nexo-cdp`, navigate, screenshot.
//!
//! Run with:
//!
//! ```sh
//! cargo run --example smoke -- https://example.com
//! ```

use std::sync::Arc;
use std::time::Duration;

use chrome_for_testing::ensure_chrome_headless_shell;
use nexo_cdp::client::CdpClient;
use nexo_cdp::session::CdpSession;
use serde_json::json;
use tokio::io::AsyncBufReadExt;
use tokio::process::Command;
use tracing::{info, warn};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,chrome_for_testing=debug".into()),
        )
        .init();

    let url = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "https://example.com".to_string());
    info!(target = %url, "smoke target");

    // 1. Ensure chrome-headless-shell is on disk + executable.
    let bin = ensure_chrome_headless_shell().await?;
    info!(binary = %bin.display(), "chrome-headless-shell ready");

    // 2. Spawn it on a high-numbered ephemeral port.
    let port = pick_free_port().await?;
    let mut child = Command::new(&bin)
        .arg(format!("--remote-debugging-port={port}"))
        .arg("--remote-debugging-address=127.0.0.1")
        .arg("--headless=new")
        .arg("--no-sandbox")
        .arg("--disable-gpu")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        .arg("about:blank")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;

    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(async move {
            let reader = tokio::io::BufReader::new(stderr);
            let mut lines = reader.lines();
            while let Ok(Some(line)) = lines.next_line().await {
                tracing::debug!(target: "chrome.stderr", "{line}");
            }
        });
    }

    // 3. Probe /json/version until the CDP server is up; grab the
    //    browser-level WebSocket URL.
    let ws_url = wait_for_ws_endpoint(port, Duration::from_secs(15)).await?;
    info!(%ws_url, "got CDP websocket endpoint");

    // 4. Connect, create a target (a new about:blank tab), attach
    //    a session to it, and run navigate + screenshot.
    let client = Arc::new(CdpClient::connect(&ws_url).await?);
    let target_id = create_target(&client, &url).await?;
    info!(%target_id, "created CDP target");

    let mut session = CdpSession::new(client.clone(), &target_id, 15_000).await?;
    session.navigate(&url).await?;
    info!("navigation complete");

    let png = session.screenshot().await?;
    info!(bytes = png.len(), "screenshot captured");

    let out_path = std::env::temp_dir().join("cft-smoke.png");
    tokio::fs::write(&out_path, &png).await?;
    println!("✓ screenshot saved to {} ({} bytes)", out_path.display(), png.len());

    // 5. Tidy up.
    drop(session);
    client.close();
    let _ = child.kill().await;
    let _ = child.wait().await;
    Ok(())
}

async fn pick_free_port() -> anyhow::Result<u16> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let port = listener.local_addr()?.port();
    drop(listener);
    Ok(port)
}

async fn wait_for_ws_endpoint(port: u16, total_timeout: Duration) -> anyhow::Result<String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()?;
    let url = format!("http://127.0.0.1:{port}/json/version");
    let deadline = tokio::time::Instant::now() + total_timeout;
    let mut last_err: Option<String> = None;
    while tokio::time::Instant::now() < deadline {
        match client.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                let body: serde_json::Value = resp.json().await?;
                if let Some(ws) = body.get("webSocketDebuggerUrl").and_then(|v| v.as_str()) {
                    return Ok(ws.to_string());
                }
                last_err = Some("response missing webSocketDebuggerUrl".into());
            }
            Ok(resp) => last_err = Some(format!("http {}", resp.status())),
            Err(e) => last_err = Some(format!("http error: {e}")),
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    warn!(?last_err, "wait_for_ws_endpoint timed out");
    anyhow::bail!(
        "CDP /json/version never came up on port {port}: {}",
        last_err.unwrap_or_else(|| "<no error captured>".into())
    )
}

async fn create_target(client: &Arc<CdpClient>, url: &str) -> anyhow::Result<String> {
    let result = client
        .send("Target.createTarget", json!({ "url": url }))
        .await?;
    let id = result
        .get("targetId")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow::anyhow!("createTarget had no targetId"))?
        .to_string();
    Ok(id)
}
