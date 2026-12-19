// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! Conservative comparisons against named JSON fields.
mod clauses;
mod extract;
mod flags;
mod narrative;
mod record;
mod reviews;
use crate::datetime;
use gl_core::{
    Claim, ClaimKind, Determinism, Evidence, EvidenceResult, Result, Score, Source, Span, VerificationInput,
    Verifier, VerifierInfo, VerifierKind,
};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub const ID: &str = "groundlens.structured";
pub struct FieldVerifier(VerifierInfo);

impl FieldVerifier {
    fn new(id: &str, kind: ClaimKind) -> Self {
        Self(VerifierInfo {
            id: id.into(),
            version: if id == ID { "0.5.0" } else { "0.2.0" }.into(),
            kind: VerifierKind::Exact,
            determinism: Determinism::Exact,
            applies_to: vec![kind],
            artefacts: vec![],
            needs_network: false,
        })
    }
    pub fn datetime() -> Self {
        Self::new(datetime::ID, ClaimKind::Temporal)
    }
    pub fn structured() -> Self {
        Self::new(ID, ClaimKind::Statement)
    }
}

pub(crate) fn field(m: regex::Match<'_>, path: &str, value: String, channel: &str) -> Claim {
    Claim {
        id: String::new(),
        kind: if channel == ID { ClaimKind::Statement } else { ClaimKind::Temporal },
        text: m.as_str().into(),
        span: Span::new(m.start(), m.end()),
        attributes: [
            ("channel".into(), channel.into()),
            ("path".into(), path.into()),
            ("expected".into(), value),
        ]
        .into(),
    }
}

pub(crate) fn qualified(answer: &str, m: regex::Match<'_>) -> bool {
    static GUARD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(no|not|never|without|sin|nunca|quizás|unable|lack\w*|\w+n.t|whether|if|may|might|unknown|unclear|except|unless|closed|unavailable)\b").unwrap()
    });
    let split = ['.', '!', '?', ';', '\n'];
    let left = answer[..m.start()].rsplit(split).next().unwrap_or("");
    let right = answer[m.end()..].split(split).next().unwrap_or("");
    GUARD.is_match(left) || GUARD.is_match(right) || answer[m.end() + right.len()..].starts_with('?')
}

fn extract(answer: &str) -> Vec<Claim> {
    static PAT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?i)\b(?:(?:average|overall|business|yelp|customer) (?:star )?rating (?:of |is )?(?<rating>[0-9](?:\.[0-9]+)?)|(?:offers?|provides?|has|have|features?|accepts?|takes?|can place|can make|allows?|with) (?<attr>outdoor seating|reservations|take[- ]?out)|free wi-?fi)\b").unwrap()
    });
    PAT.captures_iter(answer)
        .map(|c| {
            let m = c.get(0).unwrap();
            let (path, mut expected) = if let Some(v) = c.name("rating") {
                ("/business_stars".to_string(), v.as_str().parse::<f64>().unwrap().to_string())
            } else if let Some(a) = c.name("attr") {
                let name = match a.as_str().to_ascii_lowercase().as_str() {
                    "outdoor seating" => "OutdoorSeating",
                    "reservations" => "RestaurantsReservations",
                    _ => "RestaurantsTakeOut",
                };
                (format!("/attributes/{name}"), "true".into())
            } else {
                ("/attributes/WiFi".into(), "free".into())
            };
            if qualified(answer, m) {
                expected.clear()
            }
            field(m, &path, expected, ID)
        })
        .collect()
}

/// Only activate on record-shaped contexts. Keep the original sentence for other channels.
pub fn prepare(
    answer: &str,
    sources: &[Source],
    claims: &mut Vec<Claim>,
    structured: bool,
    datetime: bool,
) -> Vec<FieldVerifier> {
    if !(structured || datetime) || !sources.iter().any(|s| s.text.trim_start().starts_with('{')) {
        return vec![];
    }
    let mut extra = if structured { extract(answer) } else { vec![] };
    let mut verifiers = vec![];
    if structured {
        let mut narrative = vec![];
        narrative::extract(answer, &mut narrative);
        // Prefer a complete predicate, including its polarity, over an inner match.
        extra.retain(|c| {
            !narrative
                .iter()
                .any(|n| n.attributes["path"] == c.attributes["path"] && n.span.overlaps(&c.span))
        });
        extra.extend(narrative);
        extra.extend(extract::labels(answer));
        flags::extract(answer, &mut extra);
        reviews::extract(answer, &mut extra);
    }
    if datetime {
        extra.extend(datetime::extract(answer));
    }
    // Keep only the outer attribution. Quoted predicates are not
    // assertions about the business. Explicit boolean paths likewise
    // supersede an incidental label match on their final component.
    let protected: Vec<_> = extra
        .iter()
        .filter(|c| {
            c.attributes["path"] == "/user_message"
                || c.attributes.get("operation").is_some_and(|op| {
                    matches!(op.as_str(), "review_quote" | "reported_opinion" | "exact_bool")
                })
        })
        .map(|c| c.span)
        .collect();
    extra.retain(|c| {
        !protected.iter().any(|q| q.start <= c.span.start && q.end >= c.span.end && *q != c.span)
    });
    if structured {
        extract::coverage(answer, &mut extra);
    }

    if extra.iter().any(|c| c.attributes["channel"] == ID) {
        verifiers.push(FieldVerifier::structured())
    }
    if extra.iter().any(|c| c.attributes["channel"] == datetime::ID) {
        verifiers.push(FieldVerifier::datetime());
    }
    if extra.is_empty() {
        return verifiers;
    }
    // Neither computed durations nor individual digits of a date are literal amounts.
    // Without a bound formula the uncovered assertion still goes to review.
    static NON_LITERAL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b[0-9]{4}-[0-9]{2}-[0-9]{2}\b|\b[0-9]+(?:\.[0-9]+)? (?:calendar )?(?:days?|hours?|minutes?|months?) (?:after|before|since|between)\b").unwrap()
    });
    let protected_numbers: Vec<_> = NON_LITERAL
        .find_iter(answer)
        .filter(|m| {
            extra.iter().any(|f| {
                f.attributes["path"].is_empty() && f.span.start <= m.start() && f.span.end >= m.end()
            })
        })
        .map(|m| Span::new(m.start(), m.end()))
        .collect();
    claims.retain(|c| {
        if c.kind == ClaimKind::Numeric && protected_numbers.iter().any(|s| s.overlaps(&c.span)) {
            return false;
        }
        !matches!(c.kind, ClaimKind::Numeric | ClaimKind::Word)
            || !extra.iter().any(|f| !f.attributes["path"].is_empty() && f.span.overlaps(&c.span))
    });
    claims.extend(extra);
    claims.sort_by_key(|c| c.span);
    for (i, c) in claims.iter_mut().enumerate() {
        c.id = format!("c{i}")
    }
    verifiers
}

fn canonical(path: &str, v: &Value) -> Option<String> {
    match path {
        "/business_stars" => v.as_f64().map(|n| n.to_string()),
        "/attributes/WiFi" => {
            Some(v.as_str()?.to_lowercase()).filter(|s| matches!(s.as_str(), "free" | "paid" | "no"))
        }
        "/name" | "/address" | "/city" | "/state" | "/status" | "/priority" | "/payment_status"
        | "/company" => Some(v.as_str()?.trim().to_lowercase()).filter(|s| !s.is_empty()),
        p if p.starts_with("/attributes/") => v.as_bool().map(|b| b.to_string()),
        _ => datetime::canonical(path, v.as_str()?),
    }
}

impl Verifier for FieldVerifier {
    fn info(&self) -> &VerifierInfo {
        &self.0
    }
    fn verify(&self, input: &VerificationInput) -> Result<Vec<Evidence>> {
        let mapped = input.claims.iter().any(|c| c.attributes.contains_key("mapped_path"));
        let records: Vec<_> = input
            .sources
            .iter()
            .filter(|s| input.scope.iter().all(|(k, v)| s.provenance.get(k) == Some(v)))
            .map(|s| {
                let json = if mapped && !crate::bound_record::unique(&s.text) {
                    None
                } else {
                    serde_json::from_str::<Value>(&s.text).ok()
                };
                json.map(|v| (&s.id, v))
            })
            .collect();
        let records: Vec<_> = if mapped && records.iter().any(Option::is_none) {
            vec![]
        } else {
            records.into_iter().flatten().collect()
        };
        let mut out = vec![];
        for c in input.claims.iter().filter(|c| c.attributes.get("channel") == Some(&self.0.id)) {
            let (Some(path), Some(expected)) = (c.attributes.get("path"), c.attributes.get("expected"))
            else {
                continue;
            };
            let (result, why, receipt) = record::compare(&records, c, path, expected);
            out.push(Evidence {
                verifier_id: self.0.id.clone(),
                verifier_version: self.0.version.clone(),
                claim_id: c.id.clone(),
                score: Score(if result == EvidenceResult::Supported { 1.0 } else { 0.0 }),
                confidence: Score(1.0),
                result,
                determinism: Determinism::Exact,
                rationale: if path.is_empty() {
                    format!("{} [unverified] {why}", c.text)
                } else {
                    format!("{} [{path}] {why}", c.text)
                },
                receipt,
                model_hash: None,
                calibration_id: None,
            });
        }
        out.sort_by_key(|e| e.sort_key());
        Ok(out)
    }
}
