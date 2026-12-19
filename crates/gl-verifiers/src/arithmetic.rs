// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! A single calculated answer, with the operation bound independently of the answer.
mod elapsed;
use gl_core::{
    Claim, ClaimKind, Determinism, Evidence, EvidenceResult, Receipt, Result, Score, Span, VerificationInput,
    Verifier, VerifierInfo, VerifierKind,
};
use serde::Deserialize;

pub const ID: &str = "groundlens.arithmetic";

pub struct Arithmetic(VerifierInfo);

impl Default for Arithmetic {
    fn default() -> Self {
        Self(VerifierInfo {
            id: ID.into(),
            version: "1.0.0".into(),
            kind: VerifierKind::Exact,
            determinism: Determinism::Exact,
            applies_to: vec![ClaimKind::Statement],
            artefacts: vec![],
            needs_network: false,
        })
    }
}

/// Keep the entire answer as one claim. Extra prose must never silently pass.
pub fn claim(answer: &str) -> Claim {
    Claim {
        id: "c0".into(),
        kind: ClaimKind::Statement,
        text: answer.into(),
        span: Span::new(0, answer.len()),
        attributes: [("channel".into(), ID.into())].into(),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Calculation {
    operation: String,
    left: String,
    right: String,
}

// Fixed point, up to 9 fractional places. No exponent, grouping or lossy rounding.
const SCALE: i128 = 1_000_000_000;
fn decimal(text: &str) -> Option<i128> {
    let s = text.strip_prefix('-').unwrap_or(text);
    let (a, b) = match s.split_once('.') {
        Some((_, "")) => return None,
        Some(pair) => pair,
        None => (s, ""),
    };
    if a.is_empty() || a.len() > 18 || b.len() > 9 || !a.bytes().chain(b.bytes()).all(|x| x.is_ascii_digit())
    {
        return None;
    }
    let n = a.parse::<i128>().ok()? * SCALE
        + if b.is_empty() { 0 } else { b.parse::<i128>().ok()? * 10_i128.pow(9 - b.len() as u32) };
    Some(if text.starts_with('-') { -n } else { n })
}

fn display(value: i128) -> String {
    let n = value.abs();
    let sign = if value < 0 { "-" } else { "" };
    format!("{sign}{}.{:09}", n / SCALE, n % SCALE).trim_end_matches('0').trim_end_matches('.').into()
}

fn calculate(source: &str, question: &str, answer: &str) -> Option<(bool, String)> {
    let c: Calculation = if source.trim_start().starts_with('{') {
        serde_json::from_str(source).ok()?
    } else {
        elapsed::month_context(source)?
    };
    let op = c.operation.as_str();
    let q = question.trim().to_lowercase();
    let answer = answer.trim();
    if let Some((unit, value)) = elapsed::interval(op, &c.left, &c.right) {
        if !elapsed::matches_question(&q, op) {
            return None;
        }
        let (number, label) = answer.split_once(' ').unwrap_or((answer, ""));
        if !label.is_empty() && !elapsed::matches_unit(&label.to_lowercase(), unit) {
            return None;
        }
        let expected = value.checked_mul(SCALE)?;
        return Some((
            decimal(number)? == expected,
            format!("{op}({}, {}) = {value} {unit}", c.left, c.right),
        ));
    }
    if !q.is_empty() && q != op {
        return None;
    }
    let a = decimal(&c.left)?;
    let b = decimal(&c.right)?;
    let percent = matches!(op, "percent_change" | "margin" | "discount");
    let candidate = decimal(if percent { answer.strip_suffix('%').unwrap_or(answer) } else { answer })?;
    // A non-terminating result or an overflow needs an explicit rounding contract.
    let divide = |n: i128, d: i128| {
        let scaled = n.checked_mul(SCALE)?;
        if d == 0 || scaled % d != 0 {
            None
        } else {
            Some(scaled / d)
        }
    };
    let (value, formula) = match op {
        "add" => (a + b, "left + right"),
        "subtract" => (a - b, "left - right"),
        "ratio" => (divide(a, b)?, "left / right"),
        "percent_change" if a > 0 => (divide((b - a) * 100, a)?, "100 × (right - left) / left"),
        "margin" | "discount" if a > 0 && b >= 0 => {
            (divide((a - b) * 100, a)?, "100 × (left - right) / left")
        }
        _ => return None,
    };
    let suffix = if percent { "%" } else { "" };
    Some((
        candidate == value,
        format!("{op}: left={}, right={}, {formula} = {}{suffix}", c.left, c.right, display(value)),
    ))
}

impl Verifier for Arithmetic {
    fn info(&self) -> &VerifierInfo {
        &self.0
    }
    fn verify(&self, input: &VerificationInput) -> Result<Vec<Evidence>> {
        let Some(c) = input.claims.iter().find(|c| c.attributes.get("channel").is_some_and(|s| s == ID))
        else {
            return Ok(vec![]);
        };
        let mut receipt = Receipt::default();
        let evaluation = match input.sources.as_slice() {
            [s] if input.scope.iter().all(|(k, v)| s.provenance.get(k) == Some(v)) => {
                receipt.source_id = Some(s.id.clone());
                calculate(&s.text, input.question.as_deref().unwrap_or_default(), &c.text)
            }
            _ => None,
        };
        let (result, rationale) = match evaluation {
            Some((true, why)) => (EvidenceResult::Supported, why),
            Some((false, why)) => (EvidenceResult::Contradicted, why),
            None => (
                EvidenceResult::Unsupported,
                "Need one in-scope calculation, compatible question and scalar answer with an exact result"
                    .into(),
            ),
        };
        Ok(vec![Evidence {
            verifier_id: ID.into(),
            verifier_version: self.0.version.clone(),
            claim_id: c.id.clone(),
            result,
            score: Score(if result == EvidenceResult::Supported { 1.0 } else { 0.0 }),
            confidence: Score(1.0),
            determinism: Determinism::Exact,
            rationale,
            receipt,
            model_hash: None,
            calibration_id: None,
        }])
    }
}
