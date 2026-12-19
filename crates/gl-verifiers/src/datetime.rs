// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! Compare named calendar dates and weekly opening intervals without a system clock.
use crate::structured::{field, qualified};
use gl_core::Claim;
use regex::Regex;
use std::sync::LazyLock;
pub const ID: &str = "groundlens.datetime";
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

pub(crate) fn date(s: &str) -> Option<String> {
    if s.len() != 10 || !s.is_ascii() || s.as_bytes()[4] != b'-' || s.as_bytes()[7] != b'-' {
        return None;
    }
    let y = s[..4].parse::<u32>().ok()?;
    let m = s[5..7].parse::<u32>().ok()?;
    let d = s[8..].parse::<u32>().ok()?;
    let last = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if y % 400 == 0 || (y % 4 == 0 && y % 100 != 0) => 29,
        2 => 28,
        _ => return None,
    };
    (y > 0 && d > 0 && d <= last && s.bytes().all(|b| b == b'-' || b.is_ascii_digit())).then(|| s.into())
}
pub(crate) fn clock(s: &str) -> Option<u32> {
    let s = s.trim().to_ascii_lowercase();
    let am = s.ends_with("am");
    let pm = s.ends_with("pm");
    let digits = s.strip_suffix("am").or_else(|| s.strip_suffix("pm")).unwrap_or(&s).trim();
    let (h, m) = match digits.split_once(':') {
        Some(pair) => pair,
        None if am || pm => (digits, "0"),
        _ => return None,
    };
    if h.len() > 2 || m.len() > 2 || !h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut h = h.parse::<u32>().ok()?;
    let m = m.parse::<u32>().ok()?;
    if am || pm {
        if !(1..=12).contains(&h) {
            return None;
        }
        h = h % 12 + if pm { 12 } else { 0 }
    }
    (h < 24 && m < 60).then_some(h * 60 + m)
}
/// A policy may explicitly use civil dates from zone-free local timestamps.
/// Reject offsets, invalid clocks and invalid dates rather than shifting days.
pub(crate) fn local_date(s: &str) -> Option<String> {
    static LOCAL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^([0-9]{4}-[0-9]{2}-[0-9]{2})(?:T(?:[01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](?:\.[0-9]+)?)?$",
        )
        .unwrap()
    });
    date(&LOCAL.captures(s)?[1])
}

pub(crate) fn canonical(path: &str, s: &str) -> Option<String> {
    if !path.starts_with("/hours/") {
        // Accept an unambiguous UTC timestamp as its calendar day. Offsets
        // other than UTC require an explicit upstream timezone convention.
        static UTC: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^([0-9]{4}-[0-9]{2}-[0-9]{2})T(?:[01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](?:\.[0-9]+)?(?:Z|\+00:?00)$").unwrap()
        });
        return if let Some(c) = UTC.captures(s) { date(&c[1]) } else { date(s) };
    }
    let s = s.to_ascii_lowercase().replace(" to ", "-").replace('–', "-");
    let (a, b) = s.split_once('-')?;
    let (a, b) = (clock(a)?, clock(b)?);
    (a != b).then(|| format!("{:02}:{:02}-{:02}:{:02}", a / 60, a % 60, b / 60, b % 60))
}
pub(crate) fn extract(answer: &str) -> Vec<Claim> {
    static DATE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:the |la )?(due[ _]date|created(?:_at)?|updated(?:_at)?|resolved(?:_at)?|closed(?:_at)?|creation date|resolution date|last updated|update date|closing date|fecha de creación|fecha de resolución|fecha de actualización|fecha de cierre|fecha de vencimiento)\s*(?:[:=]|on\b|is\b|was\b|fue\b|es\b|el\b)\s*([0-9]{1,4}[-/][0-9]{1,2}[-/][0-9]{1,4})\b").unwrap()
    });
    static HOURS: LazyLock<Regex> = LazyLock::new(|| {
        let t = r"(?:[0-9]{1,2}(?::[0-9]{2})? *(?:am|pm)|[0-9]{1,2}:[0-9]{2})";
        let name = r"(?:Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday)";
        let d = format!(
            r"(?:daily|every day|seven days a week|7 days a week|{name}s?(?: (?:to|through) {name}s?)?)"
        );
        Regex::new(&format!(
            r"(?i)\b(?:({d})[, :]+(?:from )?)?({t}(?: +to +| *[-–] *){t})(?:[, ]+(?:(?:from|on) )?({d}))?\b"
        ))
        .unwrap()
    });
    let mut out = vec![];
    for c in DATE.captures_iter(answer) {
        let m = c.get(0).unwrap();
        let mut key = match c[1].to_lowercase().as_str() {
            "creation date" | "fecha de creación" => "created_at".into(),
            "resolution date" | "fecha de resolución" => "resolved_at".into(),
            "last updated" | "update date" | "fecha de actualización" => "updated_at".into(),
            "closing date" | "fecha de cierre" => "closed_at".into(),
            "fecha de vencimiento" => "due_date".into(),
            s => s.replace(' ', "_"),
        };
        if !key.ends_with("_at") && key != "due_date" {
            key.push_str("_at")
        }
        let value = if qualified(answer, m) { None } else { date(&c[2]) };
        out.push(field(m, &format!("/{key}"), value.unwrap_or_default(), ID))
    }
    for c in HOURS.captures_iter(answer) {
        let m = c.get(0).unwrap();
        let day = c.get(1).or_else(|| c.get(3));
        let left = answer[..m.start()].rsplit(['.', '!', '?', ';', '\n']).next().unwrap_or("").to_lowercase();
        let right = answer[m.end()..].split(['.', '!', '?', ';', '\n']).next().unwrap_or("").to_lowercase();
        let ambiguous = day.is_none()
            || (c.get(1).is_some() && c.get(3).is_some())
            || qualified(answer, m)
            || left.contains("happy hour")
            || right.contains("extended hours")
            // In a list the next weekday can introduce its own interval.
            || (c.get(3).is_some() && (right.starts_with(" from ") || right.starts_with(": ")))
            || left.ends_with("through ")
            || left.ends_with(" to ")
            || right.starts_with(" through ")
            || right.starts_with(" to ");
        let day = day.map_or("", |x| x.as_str());
        let index =
            |word: &str| DAYS.iter().position(|d| d.eq_ignore_ascii_case(word.trim_end_matches(['s', 'S'])));
        let first = day.split_whitespace().next().and_then(index);
        let last = day.split_whitespace().last().and_then(index);
        let value = if ambiguous { None } else { canonical("/hours/", &c[2]) };
        for (i, d) in DAYS.iter().enumerate() {
            if let (Some(a), Some(b)) = (first, last) {
                if (i + 7 - a) % 7 > (b + 7 - a) % 7 {
                    continue;
                }
            }
            let path = if day.is_empty() { "/hours".into() } else { format!("/hours/{d}") };
            out.push(field(m, &path, value.clone().unwrap_or_default(), ID));
            if day.is_empty() {
                break;
            }
        }
    }
    out
}
