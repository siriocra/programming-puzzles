//! everybody.codes. All endpoints and the encryption scheme are in this file.
//!
//! Inputs and descriptions are AES-CBC encrypted per part. The key for part N
//! appears once the part is unlocked; the IV is the first 16 bytes of the key.
use std::collections::HashMap;
use std::io::Write;
use std::process::{Command, Stdio};

use crate::html::{self, Example};
use crate::id::Puzzle;
use crate::{Outcome, config, http, json, store};

fn api() -> String {
    config::base("EC_API_URL", "https://api.everybody.codes")
}

fn assets() -> String {
    config::base("EC_ASSETS_URL", "https://everybody.codes/assets")
}

fn cookie() -> Result<String, String> {
    Ok(format!("everybody-codes={}", config::require("EC_TOKEN")?))
}

fn get_object(url: &str, cookie: Option<&str>) -> Result<HashMap<String, String>, String> {
    let body = http::request(url, cookie, None)?;
    json::object(&body).ok_or_else(|| format!("unexpected response from {url}"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn decrypt(data: &str, key: &str) -> Result<String, String> {
    let cipher = match key.len() {
        16 => "-aes-128-cbc",
        32 => "-aes-256-cbc",
        n => return Err(format!("unexpected key length {n}")),
    };
    if data.len() % 2 != 0 || !data.is_ascii() {
        return Err("encrypted data is not hex".into());
    }
    let bytes = (0..data.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&data[i..i + 2], 16))
        .collect::<Result<Vec<u8>, _>>()
        .map_err(|_| "encrypted data is not hex")?;
    let mut child = Command::new("openssl")
        .args(["enc", "-d", cipher, "-K", &hex(key.as_bytes()), "-iv", &hex(&key.as_bytes()[..16])])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot run openssl: {e}"))?;
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(&bytes));
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let _ = writer.join();
    if !out.status.success() {
        return Err("decryption failed (wrong key or changed format)".into());
    }
    String::from_utf8(out.stdout).map_err(|_| "decrypted data is not text".into())
}

pub fn fetch(p: &Puzzle) -> Result<Vec<(u8, Example)>, String> {
    let cookie = cookie()?;
    let me = get_object(&format!("{}/user/me", api()), Some(&cookie))?;
    let seed = me.get("seed").filter(|s| s.parse::<u32>().is_ok_and(|v| v > 0));
    let seed = seed.ok_or("no seed in your profile: is EC_TOKEN valid?")?;
    let (event, quest) = (&p.event, p.number);

    let keys = get_object(&format!("{}/event/{event}/quest/{quest}", api()), Some(&cookie))?;
    let inputs = get_object(&format!("{}/{event}/{quest}/input/{seed}.json", assets()), None)?;
    // Examples are a bonus: keep going if the description is unavailable.
    let descriptions = get_object(&format!("{}/{event}/{quest}/description.json", assets()), None)
        .unwrap_or_else(|e| {
            println!("no examples: {e}");
            HashMap::new()
        });

    let mut examples = Vec::new();
    for part in 1..=p.parts() {
        let Some(key) = keys.get(&format!("key{part}")) else {
            println!("part {part} is still locked");
            continue;
        };
        let file = store::input_file(p, part);
        if let Some(data) = inputs.get(&part.to_string()).filter(|_| !file.exists()) {
            store::write(&file, &decrypt(data, key)?)?;
            println!("saved {}", store::show(&file));
        }
        if let Some(data) = descriptions.get(&part.to_string()) {
            match decrypt(data, key) {
                Ok(page) => examples.extend(html::ec_example(&page).map(|e| (part, e))),
                Err(e) => println!("no example for part {part}: {e}"),
            }
        }
    }
    Ok(examples)
}

pub fn submit(p: &Puzzle, part: u8, answer: &str) -> Result<Outcome, String> {
    let url = format!("{}/event/{}/quest/{}/part/{part}/answer", api(), p.event, p.number);
    let body = format!("{{\"answer\":\"{}\"}}", json::escape(answer));
    let reply = http::request(&url, Some(&cookie()?), Some(("application/json", &body)))?;
    let Some(fields) = json::object(&reply) else {
        return Ok(Outcome::Other(reply));
    };
    let is = |k: &str| fields.get(k).map(String::as_str) == Some("true");
    Ok(match fields.get("correct").map(String::as_str) {
        Some("true") => Outcome::Right("Correct!".into()),
        Some("false") => Outcome::Wrong(format!(
            "Wrong. Length {}, first character {}.",
            if is("lengthCorrect") { "is right" } else { "is wrong" },
            if is("firstCorrect") { "is right" } else { "is wrong" },
        )),
        _ => Outcome::Other(reply),
    })
}
