// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! Conservative comparisons against named JSON fields.
use crate::datetime;
use gl_core::{
    Claim, ClaimKind, Determinism, Evidence, EvidenceResult, Receipt, Result, Score, Source, Span,
    VerificationInput, Verifier, VerifierInfo, VerifierKind,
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
            version: "0.1.0".into(),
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
        Regex::new(r"(?i)\b(no|not|never|without|unable|lack\w*|\w+n.t|whether|if|may|might|unknown|unclear|except|unless|closed|unavailable)\b").unwrap()
    });
    let split = ['.', '!', '?', ';', '\n'];
    let left = answer[..m.start()].rsplit(split).next().unwrap_or("");
    let right = answer[m.end()..].split(split).next().unwrap_or("");
    GUARD.is_match(left) || GUARD.is_match(right) || answer[m.end() + right.len()..].starts_with('?')
}

fn extract(answer: &str) -> Vec<Claim> {
    static PAT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?i)\b(?:(?:average|overall|business|yelp|customer) (?:star )?rating (?:of |is )?(?<rating>[0-9](?:\.[0-9]+)?)|(?<key>status|priority|payment_status)\s*[:=]\s*(?<value>[\w-]+(?: [\w-]+)*)|(?:offers?|provides?|has|have|features?|accepts?|takes?|allows?|with) (?<attr>outdoor seating|reservations|take[- ]?out)|free wi-?fi)\b").unwrap()
    });
    PAT.captures_iter(answer)
        .map(|c| {
            let m = c.get(0).unwrap();
            let (path, mut expected) = if let Some(v) = c.name("rating") {
                ("/business_stars".to_string(), v.as_str().parse::<f64>().unwrap().to_string())
            } else if let Some(k) = c.name("key") {
                (format!("/{}", k.as_str().to_lowercase()), c["value"].to_lowercase())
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
    if !extra.is_empty() {
        verifiers.push(FieldVerifier::structured())
    }
    let times = if datetime { datetime::extract(answer) } else { vec![] };
    if !times.is_empty() {
        verifiers.push(FieldVerifier::datetime());
        extra.extend(times)
    }
    if extra.is_empty() {
        return verifiers;
    }
    claims.retain(|c| {
        !matches!(c.kind, ClaimKind::Numeric | ClaimKind::Word)
            || !extra.iter().any(|f| f.span.overlaps(&c.span))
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
        "/status" | "/priority" | "/payment_status" => {
            Some(v.as_str()?.trim().to_lowercase()).filter(|s| !s.is_empty())
        }
        p if p.starts_with("/attributes/") => v.as_bool().map(|b| b.to_string()),
        _ => datetime::canonical(path, v.as_str()?),
    }
}

impl Verifier for FieldVerifier {
    fn info(&self) -> &VerifierInfo {
        &self.0
    }
    fn verify(&self, input: &VerificationInput) -> Result<Vec<Evidence>> {
        let records: Vec<_> = input
            .sources
            .iter()
            .filter(|s| input.scope.iter().all(|(k, v)| s.provenance.get(k) == Some(v)))
            .filter_map(|s| serde_json::from_str::<Value>(&s.text).ok().map(|json| (&s.id, json)))
            .collect();
        let mut out = vec![];
        for c in input.claims.iter().filter(|c| c.attributes.get("channel") == Some(&self.0.id)) {
            let (Some(path), Some(expected)) = (c.attributes.get("path"), c.attributes.get("expected"))
            else {
                continue;
            };
            let values: Vec<_> = records
                .iter()
                .filter_map(|(id, json)| json.pointer(path).map(|v| (*id, v, canonical(path, v))))
                .collect();
            let mut receipt =
                Receipt { source_id: None, source_span: None, source_text: None, notes: vec![path.clone()] };
            let (result, why) = match values.first() {
                _ if expected.is_empty() => {
                    (EvidenceResult::Unsupported, "ambiguous or qualified statement".to_string())
                }
                None => (EvidenceResult::Unsupported, "missing field in scoped records".into()),
                Some((_, _, None)) => {
                    (EvidenceResult::Unsupported, "invalid or ambiguous source value".into())
                }
                Some((_, _, v)) if values.iter().any(|x| &x.2 != v) => {
                    (EvidenceResult::Unsupported, "conflicting or ambiguous records".into())
                }
                Some((id, v, Some(actual))) => {
                    receipt.source_id = Some((*id).clone());
                    let result = if expected == actual {
                        EvidenceResult::Supported
                    } else {
                        EvidenceResult::Contradicted
                    };
                    (result, format!("claimed {expected}, found {v} in {id}"))
                }
            };
            out.push(Evidence {
                verifier_id: self.0.id.clone(),
                verifier_version: self.0.version.clone(),
                claim_id: c.id.clone(),
                score: Score(if result == EvidenceResult::Supported { 1.0 } else { 0.0 }),
                confidence: Score(1.0),
                result,
                determinism: Determinism::Exact,
                rationale: format!("{} [{path}] {why}", c.text),
                receipt,
                model_hash: None,
                calibration_id: None,
            });
        }
        out.sort_by_key(|e| e.sort_key());
        Ok(out)
    }
}
