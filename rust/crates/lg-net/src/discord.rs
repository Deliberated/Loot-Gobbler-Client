//! Discord webhooks (Java `Discord`): a picture posted to one, and a webhook's name looked up. Each call waits for its
//! answer (call it off the window's thread); a failure comes back as a short message.

use std::time::Duration;

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(10)).timeout(Duration::from_secs(30)).build()
}

/// What went wrong, in a few words (never the URL: it holds the webhook's secret).
fn failure(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(404 | 401, _) => "The webhook no longer exists - check the URL".into(),
        ureq::Error::Status(429, _) => "Discord asks to wait a moment (too many posts)".into(),
        ureq::Error::Status(code, _) => format!("Discord answered {code}"),
        ureq::Error::Transport(t) => format!("Discord not reachable ({})", t.kind()),
    }
}

/// Posts a PNG (with a line of text above it, if any) to a webhook.
pub fn post_image(url: &str, png: &[u8], file_name: &str, content: &str) -> Result<(), String> {
    let boundary = format!(
        "lootgobbler{:016x}",
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64)
    );
    let payload = lg_world::json::Json::Object(vec![("content".into(), lg_world::json::Json::String(content.to_string()))]).write();
    let mut body: Vec<u8> = Vec::with_capacity(png.len() + 512);
    body.extend(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"payload_json\"\r\nContent-Type: application/json\r\n\r\n{payload}\r\n"
        )
        .as_bytes(),
    );
    body.extend(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"files[0]\"; filename=\"{file_name}\"\r\nContent-Type: image/png\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(png);
    body.extend(format!("\r\n--{boundary}--\r\n").as_bytes());
    agent()
        .post(url.trim())
        .set("Content-Type", &format!("multipart/form-data; boundary={boundary}"))
        .send_bytes(&body)
        .map(|_| ())
        .map_err(failure)
}

/// The webhook's name as set in Discord (it answers with it when the URL works).
pub fn fetch_name(url: &str) -> Result<String, String> {
    let r = agent().get(url.trim()).call().map_err(failure)?;
    let t = r.into_string().map_err(|e| e.to_string())?;
    let j = lg_world::json::parse(&t)?;
    Ok(j.get("name").and_then(|n| n.as_string().ok()).filter(|n| !n.is_empty()).unwrap_or_else(|| "Webhook".into()))
}
