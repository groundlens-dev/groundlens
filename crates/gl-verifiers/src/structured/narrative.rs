// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! Bounded business descriptions. Never search reviews for a matching value.
use super::{field, qualified, ID};
use gl_core::Claim;
use regex::Regex;
use std::sync::LazyLock;

pub(super) fn extract(text: &str, out: &mut Vec<Claim>) {
    static LOCATION: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
        r"(?i)\b(?:is )?(?:located|situated) (?:at (?<address>[0-9][\p{L}\d .#'/&-]{1,90}?(?:, (?:ste|suite|unit) [\w-]+)?)(?:, (?:in )?| in )|in )",
        r"(?<city>[\p{L}.'-]+(?: [\p{L}.'-]+){0,5}), (?<state>(?-i:[A-Z]{2})|california)\b"
    )).unwrap()
    });
    static NAME: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?i)(?:^|[.!?\n]\s*)(?<name>[\p{L}\d][\p{L}\d &'’/-]{0,80}?)(?:, | is )(?:a |an )?(?:[\w-]+ ){0,5}(?:located|situated) (?:in|at)\b"
    ).unwrap()
    });
    static CATEGORIES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
        r"(?i)\b(?:(?:it |the restaurant |the business )?(?:is categorized (?:under|as)|falls under (?:the categories of )?)|categories include|categories:) ",
        r"(?<list>[\p{L}\d &'()/-]+(?:, [\p{L}\d &'()/-]+){0,12})"
    )).unwrap()
    });
    static BOOL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
        r"(?i)(?:^|[.!?]\s+)(?<all>(?:they |it |the (?:restaurant|business|bar|cafe) )?",
        r"(?:(?:(?<neg>does not |do not |doesn't |don't )?(?:accepts?|takes?|offers?|provides?|has|have) ",
        r"(?<attribute>reservations|take-?out|outdoor seating|a parking lot|street parking|valet parking|garage parking|free wi-?fi))",
        r"|(?<passive>reservations|take-?out|outdoor seating|street parking|valet parking|garage parking) (?:are|is) (?<not>not )?(?:available|accepted)",
        r"|(?:is |are )?(?<group>good for groups|suitable for groups|group-friendly)))\b"
    )).unwrap()
    });
    static RATING: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?i)\b(?:it|the restaurant|the business) has (?:an? )?(?:(?:overall|average|business|yelp) )?rating of ([0-5](?:\.\d+)?) stars\b"
    ).unwrap()
    });
    for c in LOCATION.captures_iter(text) {
        let m = c.get(0).unwrap();
        if qualified(text, m) || c["city"].contains(". ") && !c["city"].starts_with("St. ") {
            continue;
        }
        let prefix = text[..m.start()].rsplit(['.', '!', '?', ';', '\n']).next().unwrap_or("").trim();
        let start = if matches!(
            prefix.to_lowercase().as_str(),
            "it" | "the restaurant" | "the business" | "the bar" | "the cafe"
        ) {
            text[..m.start()].rfind(prefix).unwrap()
        } else {
            m.start()
        };
        let city = c.name("city").unwrap();
        // A city match does not establish a district or proximity.
        static DISTRICT: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r"(?i)^(?:downtown |central |the heart of |the (?:[a-z]+ ){0,3}(?:town|city|village) of )",
            )
            .unwrap()
        });
        let modifier = DISTRICT.find(city.as_str()).map_or("", |v| v.as_str());
        for key in ["address", "city", "state"] {
            if let Some(v) = c.name(key) {
                let mut expected = v.as_str().to_lowercase();
                if key == "state" && expected == "california" {
                    expected = "ca".into();
                }
                let mut claim = field(m, &format!("/{key}"), expected, ID);
                let start = if modifier.is_empty() || key == "address" {
                    start
                } else {
                    city.start() + modifier.len()
                };
                if key == "city" && !modifier.is_empty() {
                    claim
                        .attributes
                        .insert("expected".into(), city.as_str()[modifier.len()..].to_lowercase());
                    claim.attributes.insert("operation".into(), "literal_only".into());
                }
                claim.span.start = start;
                if key == "address" {
                    claim.span.end = v.end();
                }
                claim.text = text[start..claim.span.end].into();
                if key == "address" || (key == "state" && v.as_str().len() != 2) {
                    claim.attributes.insert("operation".into(), "literal_only".into());
                }
                out.push(claim);
            }
        }
    }
    for c in NAME.captures_iter(text) {
        let m = c.name("name").unwrap();
        let name = m.as_str().to_lowercase();
        if !matches!(
            name.as_str(),
            "it" | "the restaurant" | "the business" | "they" | "the bar" | "the cafe"
        ) && !qualified(text, m)
        {
            let mut claim = field(m, "/name", name, ID);
            claim.attributes.insert("operation".into(), "literal_only".into());
            out.push(claim);
        }
    }
    for c in CATEGORIES.captures_iter(text) {
        let m = c.get(0).unwrap();
        if !qualified(text, m) {
            out.push(field(m, "/categories", c["list"].trim().to_lowercase(), ID));
        }
    }
    for c in BOOL.captures_iter(text) {
        let m = c.name("all").unwrap();
        if !text[m.end()..].trim_start().starts_with(['.', '!']) && !text[m.end()..].trim().is_empty() {
            continue;
        }
        if text[m.end()..].starts_with('.') && text[m.end() + 1..].starts_with(char::is_alphanumeric) {
            continue;
        }
        let neg = c.name("neg").is_some() || c.name("not").is_some();
        let attr = c
            .name("attribute")
            .or_else(|| c.name("passive"))
            .or_else(|| c.name("group"))
            .unwrap()
            .as_str()
            .to_lowercase();
        let (key, value) = match attr.as_str() {
            "reservations" => ("RestaurantsReservations", (!neg).to_string()),
            "takeout" | "take-out" => ("RestaurantsTakeOut", (!neg).to_string()),
            "outdoor seating" => ("OutdoorSeating", (!neg).to_string()),
            "a parking lot" => ("BusinessParking/lot", (!neg).to_string()),
            "street parking" => ("BusinessParking/street", (!neg).to_string()),
            "garage parking" => ("BusinessParking/garage", (!neg).to_string()),
            "valet parking" => ("BusinessParking/valet", (!neg).to_string()),
            "free wifi" | "free wi-fi" if !neg => ("WiFi", "free".into()),
            _ if c.name("group").is_some() => ("RestaurantsGoodForGroups", "true".into()),
            _ => continue,
        };
        out.push(field(m, &format!("/attributes/{key}"), value, ID));
    }
    amenities(text, out);
    for c in RATING.captures_iter(text) {
        let m = c.get(0).unwrap();
        if !qualified(text, m) {
            out.push(field(m, "/business_stars", c[1].parse::<f64>().unwrap().to_string(), ID));
        }
    }
}

/// Only consume explicit amenities after a business predicate. Stop at
/// unknown list entries and leave the rest visible to coverage.
fn amenities(text: &str, out: &mut Vec<Claim>) {
    const SERVICE: &str = r"outdoor seating|reservations|take-?out|free wi-?fi|wi-?fi|(?:street|garage|lot|validated|valet) parking";
    static LIST: LazyLock<Regex> = LazyLock::new(|| {
        let subject = r"(?i)\b(?:(?:it|they|the restaurant|the business|the establishment) )?";
        let verb = r"(?:offers?|provides?|features?|has|have|amenities include) ";
        Regex::new(&format!(r"{subject}{verb}(?:{SERVICE})(?:(?:, (?:and )?| and )(?:{SERVICE})){{0,12}}\b"))
            .unwrap()
    });
    static ITEM: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("(?i){SERVICE}")).unwrap());
    static GUARD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:reviews?|reviewers?|according|customers?|other|possibly|could|previously|used to|only|except|or|reportedly|nearby)\b").unwrap()
    });
    for m in LIST.find_iter(text) {
        let stops = ['.', '!', '?', ';', '\n'];
        let before = text[..m.start()].rsplit(stops).next().unwrap_or("");
        let after = text[m.end()..].split(stops).next().unwrap_or("");
        if qualified(text, m) || GUARD.is_match(before) || GUARD.is_match(after) {
            continue;
        }
        if !after.is_empty() && !after.starts_with(", ") && !after.starts_with(" and ") {
            continue;
        }
        let mut start = m.start();
        for item in ITEM.find_iter(m.as_str()) {
            let end = m.start() + item.end();
            let token = item.as_str().to_lowercase();
            let key = match token.as_str() {
                "outdoor seating" => "OutdoorSeating",
                "reservations" => "RestaurantsReservations",
                "take-out" | "takeout" => "RestaurantsTakeOut",
                "wi-fi" | "wifi" | "free wifi" | "free wi-fi" => "WiFi",
                "street parking" => "BusinessParking/street",
                "garage parking" => "BusinessParking/garage",
                "lot parking" => "BusinessParking/lot",
                "validated parking" => "BusinessParking/validated",
                "valet parking" => "BusinessParking/valet",
                _ => break,
            };
            let value = if key != "WiFi" {
                "true"
            } else if token.starts_with("free") {
                "free"
            } else {
                "available"
            };
            let mut claim = field(m, &format!("/attributes/{key}"), value.into(), ID);
            claim.span = gl_core::Span::new(start, end);
            claim.text = text[start..end].into();
            if !out
                .iter()
                .any(|c| c.attributes["path"] == claim.attributes["path"] && c.span.overlaps(&claim.span))
            {
                out.push(claim);
            }
            start = end;
        }
    }
}
