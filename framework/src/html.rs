//! Pulls examples and expected answers out of puzzle descriptions (heuristics).

pub struct Example {
    pub input: String,
    pub answer: Option<String>,
}

/// Inner HTML of each `<tag ...>..</tag>` with its start offset (no self-nesting).
fn blocks<'a>(html: &'a str, tag: &str) -> Vec<(usize, &'a str)> {
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(i) = html[from..].find(&open) {
        let start = from + i;
        let after = start + open.len();
        from = after;
        if !html[after..].starts_with(['>', ' ', '\n']) {
            continue;
        }
        let Some(gt) = html[after..].find('>') else { break };
        let body = after + gt + 1;
        let Some(len) = html[body..].find(&close) else { break };
        found.push((start, &html[body..body + len]));
        from = body + len + close.len();
    }
    found
}

pub fn text(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.replace("<br>", "\n").replace("<br/>", "\n").chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

/// The first `<pre>` introduced by the word "example", else the first `<pre>`.
fn example_block(html: &str) -> Option<String> {
    let pres = blocks(html, "pre");
    let mut previous = 0;
    let mut chosen = None;
    for &(at, body) in &pres {
        let intro = text(&html[previous..at]).to_lowercase();
        if chosen.is_none() && (intro.contains("example") || intro.contains("for instance")) {
            chosen = Some(body);
        }
        previous = at + body.len();
    }
    let body = chosen.or(pres.first().map(|p| p.1))?;
    Some(text(body).trim_matches('\n').to_string())
}

/// The last short highlighted value outside `<pre>` blocks.
fn answer_in(html: &str, tags: &[&str]) -> Option<String> {
    let mut outside = html.to_string();
    for (_, body) in blocks(html, "pre") {
        outside = outside.replace(body, "");
    }
    let mut hits: Vec<(usize, String)> = tags
        .iter()
        .flat_map(|t| blocks(&outside, t))
        .map(|(at, body)| (at, text(body).trim().to_string()))
        .filter(|(_, v)| {
            !v.is_empty()
                && !v.contains(char::is_whitespace)
                && (v.chars().any(|c| c.is_ascii_digit()) || v.chars().all(|c| !c.is_lowercase()))
        })
        .collect();
    hits.sort();
    hits.pop().map(|h| h.1)
}

/// Advent of Code: one `<article class="day-desc">` per unlocked part.
pub fn aoc_examples(page: &str) -> Vec<Option<Example>> {
    let mut first_input: Option<String> = None;
    blocks(page, "article")
        .into_iter()
        .map(|(_, part)| {
            // Part 2 often reuses the part 1 example without repeating it.
            let input = example_block(part).or_else(|| first_input.clone())?;
            first_input.get_or_insert_with(|| input.clone());
            // Answers are written <code><em>N</em></code> or <em><code>N</code></em>.
            let marked: String = blocks(part, "code")
                .into_iter()
                .filter(|(at, body)| body.starts_with("<em>") || part[..*at].ends_with("<em>"))
                .map(|(_, body)| format!("<b>{}</b>", text(body)))
                .collect();
            Some(Example { input, answer: answer_in(&marked, &["b"]) })
        })
        .collect()
}

/// Everybody Codes: the description of a single part.
pub fn ec_example(part: &str) -> Option<Example> {
    let input = example_block(part)?;
    Some(Example { input, answer: answer_in(part, &["b", "strong", "em", "code"]) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aoc_two_parts() {
        let page = "<article class=\"day-desc\"><p>For example:</p><pre><code>1 &lt; 2\n3\n</code></pre>\
            <p>Here <code>9</code>, total <code><em>11</em></code>.</p></article>\
            <article class=\"day-desc\"><p>Now it is <em><code>31</code></em>.</p></article>";
        let ex = aoc_examples(page);
        let one = ex[0].as_ref().unwrap();
        let two = ex[1].as_ref().unwrap();
        assert_eq!((one.input.as_str(), one.answer.as_deref()), ("1 < 2\n3", Some("11")));
        assert_eq!((two.input.as_str(), two.answer.as_deref()), ("1 < 2\n3", Some("31")));
    }

    #[test]
    fn ec_part() {
        let ex = ec_example("<p>Example:</p><pre>A,B,C</pre><p>The word is <b>CAB</b>.</p>").unwrap();
        assert_eq!((ex.input.as_str(), ex.answer.as_deref()), ("A,B,C", Some("CAB")));
    }
}
