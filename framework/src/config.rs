//! Repository root and secrets (.env or environment variables).
use std::{env, fs, path::PathBuf};

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn from_dotenv(key: &str) -> Option<String> {
    let text = fs::read_to_string(root().join(".env")).ok()?;
    text.lines().filter(|l| !l.trim_start().starts_with('#')).find_map(|line| {
        let (k, v) = line.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches('"').to_string())
    })
}

pub fn get(key: &str) -> Option<String> {
    env::var(key).ok().or_else(|| from_dotenv(key)).filter(|v| !v.is_empty())
}

pub fn require(key: &str) -> Result<String, String> {
    get(key).ok_or_else(|| format!("{key} is not set: copy .env.example to .env and fill it in"))
}

pub fn user_agent() -> String {
    get("USER_AGENT").unwrap_or_else(|| "puzzle-framework (set USER_AGENT in .env)".into())
}

/// Base URLs can be overridden from the process environment only (for testing),
/// never from .env, so a committed file cannot redirect your cookies.
pub fn base(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}
