//! Tiny wrapper around `curl`. Headers go through stdin so cookies never show up in `ps`.
use std::io::Write;
use std::process::{Command, Stdio};

use crate::config;

fn quote(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace(['\n', '\r'], ""))
}

/// `body` is (content type, data) and turns the request into a POST.
pub fn request(url: &str, cookie: Option<&str>, body: Option<(&str, &str)>) -> Result<String, String> {
    let mut cfg = format!("url = {}\nuser-agent = {}\n", quote(url), quote(&config::user_agent()));
    if let Some(c) = cookie {
        cfg += &format!("header = {}\n", quote(&format!("Cookie: {c}")));
    }
    if let Some((kind, data)) = body {
        cfg += &format!("header = {}\ndata-raw = {}\n", quote(&format!("Content-Type: {kind}")), quote(data));
    }
    let mut child = Command::new("curl")
        .args(["--silent", "--show-error", "--max-time", "30", "--write-out", "\n%{http_code}", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot run curl: {e}"))?;
    child.stdin.take().unwrap().write_all(cfg.as_bytes()).map_err(|e| e.to_string())?;
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("curl failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let (content, code) = text.rsplit_once('\n').ok_or("empty response")?;
    if code != "200" {
        return Err(format!("{url} returned HTTP {code} (locked puzzle, or missing/expired cookie?)"));
    }
    Ok(content.to_string())
}
