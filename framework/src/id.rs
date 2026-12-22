//! Which puzzle is meant, and where its files live.
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Site {
    Aoc,
    Ec,
}

#[derive(Clone, Debug)]
pub struct Puzzle {
    pub site: Site,
    /// Year ("2026"), or an Everybody Codes story number ("3").
    pub event: String,
    pub number: u32,
}

impl Puzzle {
    pub fn parse(site: &str, event: &str, number: &str) -> Result<Puzzle, String> {
        let site = match site {
            "aoc" => Site::Aoc,
            "ec" => Site::Ec,
            _ => return Err(format!("unknown site '{site}', use aoc or ec")),
        };
        let digits = event.strip_prefix("story").or_else(|| event.strip_prefix('s')).unwrap_or(event);
        let value: u32 = digits.parse().map_err(|_| format!("bad year or story '{event}'"))?;
        match site {
            Site::Aoc if value < 2015 => return Err("Advent of Code needs a year, e.g. 2026".into()),
            Site::Ec if value == 0 => return Err("story numbers start at 1".into()),
            _ => {}
        }
        let number: u32 = number.parse().map_err(|_| format!("bad puzzle number '{number}'"))?;
        if number == 0 || number > 99 {
            return Err("puzzle number must be 1..99".into());
        }
        Ok(Puzzle { site, event: value.to_string(), number })
    }

    pub fn parts(&self) -> u8 {
        match self.site {
            Site::Aoc => 2,
            Site::Ec => 3,
        }
    }

    /// e.g. `aoc/2026/day01` or `ec/story3/quest01`; used under tests/ and inputs/.
    pub fn dir(&self) -> PathBuf {
        let n = self.number;
        match self.site {
            Site::Aoc => PathBuf::from(format!("aoc/{}/day{n:02}", self.event)),
            Site::Ec if self.is_story() => PathBuf::from(format!("ec/story{}/quest{n:02}", self.event)),
            Site::Ec => PathBuf::from(format!("ec/{}/quest{n:02}", self.event)),
        }
    }

    pub fn is_story(&self) -> bool {
        self.event.parse::<u32>().is_ok_and(|v| v < 2000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths() {
        assert_eq!(Puzzle::parse("aoc", "2026", "1").unwrap().dir(), PathBuf::from("aoc/2026/day01"));
        assert_eq!(Puzzle::parse("ec", "s3", "1").unwrap().dir(), PathBuf::from("ec/story3/quest01"));
        assert_eq!(Puzzle::parse("ec", "2025", "12").unwrap().dir(), PathBuf::from("ec/2025/quest12"));
        assert!(Puzzle::parse("aoc", "../x", "1").is_err());
    }
}
