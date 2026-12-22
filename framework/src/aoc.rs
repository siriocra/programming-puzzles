//! adventofcode.com
use crate::html::{self, Example};
use crate::id::Puzzle;
use crate::{Outcome, config, http, store};

fn url(p: &Puzzle) -> String {
    let base = config::base("AOC_BASE_URL", "https://adventofcode.com");
    format!("{base}/{}/day/{}", p.event, p.number)
}

fn cookie() -> Result<String, String> {
    Ok(format!("session={}", config::require("AOC_SESSION")?))
}

/// Downloads the input once, then re-reads the page for examples.
pub fn fetch(p: &Puzzle) -> Result<Vec<(u8, Example)>, String> {
    let cookie = cookie()?;
    let input = store::input_file(p, 1);
    if !input.exists() {
        let body = http::request(&format!("{}/input", url(p)), Some(&cookie), None)?;
        store::write(&input, &body)?;
        println!("saved {}", store::show(&input));
    }
    let page = http::request(&url(p), Some(&cookie), None)?;
    Ok(html::aoc_examples(&page)
        .into_iter()
        .zip(1..)
        .filter_map(|(e, part)| Some((part, e?)))
        .collect())
}

pub fn submit(p: &Puzzle, part: u8, answer: &str) -> Result<Outcome, String> {
    let body = format!("level={part}&answer={}", urlencode(answer));
    let page = http::request(
        &format!("{}/answer", url(p)),
        Some(&cookie()?),
        Some(("application/x-www-form-urlencoded", &body)),
    )?;
    let start = page.find("<article").unwrap_or(0);
    let end = page.find("</article>").unwrap_or(page.len()).max(start);
    let message = html::text(&page[start..end]).trim().to_string();
    Ok(if message.contains("That's the right answer") {
        Outcome::Right(message)
    } else if message.contains("That's not the right answer") {
        Outcome::Wrong(message)
    } else {
        // Cooldown, already solved, or an unexpected page: nothing to record.
        Outcome::Other(message)
    })
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}
