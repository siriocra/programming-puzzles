//! Just enough JSON: read top-level fields of a flat object.
use std::collections::HashMap;
use std::iter::Peekable;
use std::str::Chars;

type It<'a> = Peekable<Chars<'a>>;

fn space(it: &mut It) {
    while it.peek().is_some_and(|c| c.is_whitespace()) {
        it.next();
    }
}

fn string(it: &mut It) -> Option<String> {
    let mut out = String::new();
    let hex = |it: &mut It| u32::from_str_radix(&it.by_ref().take(4).collect::<String>(), 16).ok();
    loop {
        match it.next()? {
            '"' => return Some(out),
            '\\' => match it.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'b' | 'f' => {}
                'u' => {
                    let mut code = hex(it)?;
                    if (0xD800..0xDC00).contains(&code) {
                        it.next();
                        it.next();
                        code = 0x10000 + ((code - 0xD800) << 10) + (hex(it)?.checked_sub(0xDC00)?);
                    }
                    out.push(char::from_u32(code)?);
                }
                c => out.push(c),
            },
            c => out.push(c),
        }
    }
}

/// Returns strings unescaped; numbers and booleans as written; nested values are skipped.
pub fn object(text: &str) -> Option<HashMap<String, String>> {
    let mut it = text.chars().peekable();
    let mut map = HashMap::new();
    space(&mut it);
    if it.next()? != '{' {
        return None;
    }
    loop {
        space(&mut it);
        match it.next()? {
            '}' => return Some(map),
            ',' => continue,
            '"' => {}
            _ => return None,
        }
        let key = string(&mut it)?;
        space(&mut it);
        if it.next()? != ':' {
            return None;
        }
        space(&mut it);
        match it.peek()? {
            '"' => {
                it.next();
                map.insert(key, string(&mut it)?);
            }
            '{' | '[' => {
                let mut depth = 0;
                loop {
                    match it.next()? {
                        '{' | '[' => depth += 1,
                        '}' | ']' => depth -= 1,
                        '"' => {
                            string(&mut it)?;
                        }
                        _ => {}
                    }
                    if depth == 0 {
                        break;
                    }
                }
            }
            _ => {
                let mut v = String::new();
                while it.peek().is_some_and(|&c| c != ',' && c != '}') {
                    v.push(it.next()?);
                }
                map.insert(key, v.trim().to_string());
            }
        }
    }
}

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 => out += &format!("\\u{:04x}", c as u32),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn flat_object() {
        let m = super::object(r#"{"a":"x\ny","b":true,"c":{"d":[1,"}"]},"e":7}"#).unwrap();
        assert_eq!((m["a"].as_str(), m["b"].as_str(), m["e"].as_str()), ("x\ny", "true", "7"));
    }
}
