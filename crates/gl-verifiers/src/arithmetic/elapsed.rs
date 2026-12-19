// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! Calendar precision is part of the evidence. Never consult the host clock.
use super::Calculation;
use crate::datetime::{clock, date};
use regex::Regex;
use std::sync::LazyLock;

fn named(s: &str) -> Option<usize> {
    [
        "january enero",
        "february febrero",
        "march marzo",
        "april abril",
        "may mayo",
        "june junio",
        "july julio",
        "august agosto",
        "september septiembre",
        "october octubre",
        "november noviembre",
        "december diciembre",
    ]
    .iter()
    .position(|pair| pair.split_whitespace().any(|m| s == m))
}

pub(super) fn month_context(s: &str) -> Option<Calculation> {
    static PAT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:estamos en|it is|we are in) ([a-z]+)[,.] (?:(?:sucedió en|ocurrió en|it happened in|the event happened in|el evento ocurrió en|el evento sucedió en) ([a-z]+)|en ([a-z]+) (?:sucedió|ocurrió)(?: tal cosa| el evento)?)\.?$").unwrap()
    });
    let text = s.trim().to_lowercase();
    let m = PAT.captures(&text)?;
    let now = named(&m[1])?;
    let then = named(m.get(2).or_else(|| m.get(3))?.as_str())?;
    if then > now {
        return None;
    }
    Some(Calculation {
        operation: "months".into(),
        left: m.get(2).or_else(|| m.get(3))?.as_str().into(),
        right: m[1].into(),
    })
}

pub(super) fn matches_question(q: &str, op: &str) -> bool {
    if q.is_empty() || q == op {
        return true;
    }
    let q = q.trim_start_matches('¿').trim_end_matches('?');
    match op {
        "months" => matches!(
            q,
            "how many months ago"
                | "how many months ago did it happen"
                | "how many months have passed"
                | "hace cuántos meses"
                | "cuántos meses han pasado"
                | "cuánto hace que sucedió"
                | "cuánto hace que sucedió tal cosa"
                | "cuánto hace que ocurrió"
        ),
        "days" => matches!(q, "how many days" | "cuántos días han pasado"),
        "hours" => matches!(q, "how many hours" | "cuántas horas han pasado"),
        "minutes" => matches!(q, "how many minutes" | "cuántos minutos han pasado"),
        _ => false,
    }
}
pub(super) fn matches_unit(label: &str, unit: &str) -> bool {
    match unit {
        "months" => matches!(label, "months" | "month" | "mes" | "meses"),
        "days" => matches!(label, "days" | "day" | "día" | "días"),
        "hours" => matches!(label, "hours" | "hour" | "hora" | "horas"),
        "minutes" => matches!(label, "minutes" | "minute" | "minuto" | "minutos"),
        _ => false,
    }
}
fn month_index(s: &str) -> Option<i128> {
    if let Some(i) = named(s) {
        return Some(i as i128);
    }
    let d = format!("{s}-01");
    date(&d)?;
    Some(12 * d[..4].parse::<i128>().ok()? + d[5..7].parse::<i128>().ok()?)
}
fn ordinal(s: &str) -> Option<i128> {
    date(s)?;
    let y = s[..4].parse::<i128>().ok()?;
    let m = s[5..7].parse::<usize>().ok()?;
    let d = s[8..].parse::<i128>().ok()?;
    let leap = y % 400 == 0 || (y % 4 == 0 && y % 100 != 0);
    let years = y - 1;
    Some(
        365 * years + years / 4 - years / 100
            + years / 400
            + [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334][m - 1]
            + i128::from(m > 2 && leap)
            + d,
    )
}
fn minute(s: &str) -> Option<i128> {
    let (day, time) = if s.len() == 5 {
        (0, s)
    } else {
        let (d, t) = s.strip_suffix('Z')?.split_once('T')?;
        (ordinal(d)?, t)
    };
    if time.len() != 5 || time.trim() != time || time.as_bytes()[2] != b':' {
        return None;
    }
    Some(day * 1440 + i128::from(clock(time)?))
}
pub(super) fn interval(op: &str, left: &str, right: &str) -> Option<(&'static str, i128)> {
    let (unit, n) = match op {
        "months" if named(left).is_some() == named(right).is_some() => {
            ("months", month_index(right)? - month_index(left)?)
        }
        "days" => ("days", ordinal(right)? - ordinal(left)?),
        "hours" | "minutes" if left.len() == right.len() => {
            let diff = minute(right)? - minute(left)?;
            if op == "hours" {
                if diff % 60 != 0 {
                    return None;
                }
                ("hours", diff / 60)
            } else {
                ("minutes", diff)
            }
        }
        _ => return None,
    };
    (n >= 0).then_some((unit, n))
}
