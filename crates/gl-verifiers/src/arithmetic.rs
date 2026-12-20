// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! A single calculated answer, with the operation bound independently of the answer.
mod elapsed;
use gl_core::bindings::{AnswerFormat, CalculationRounding, Derived, RoundingMode};
use gl_core::{
    Claim, ClaimKind, Determinism, Evidence, EvidenceResult, Receipt, Result, Score, Span, VerificationInput,
    Verifier, VerifierInfo, VerifierKind,
};
use serde::Deserialize;

pub const ID: &str = "groundlens.arithmetic";

pub struct Arithmetic {
    info: VerifierInfo,
    rounding: Option<CalculationRounding>,
    rules: Vec<Derived>,
}

impl Default for Arithmetic {
    fn default() -> Self {
        Self {
            rounding: None,
            rules: vec![],
            info: VerifierInfo {
                id: ID.into(),
                version: "1.0.0".into(),
                kind: VerifierKind::Exact,
                determinism: Determinism::Exact,
                applies_to: vec![ClaimKind::Statement],
                artefacts: vec![],
                needs_network: false,
            },
        }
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

/// The policy binds the entire statement. Only the scalar can vary.
pub fn capture<'a>(rule: &Derived, text: &'a str) -> Option<&'a str> {
    captures(rule, text).next()
}

fn captures<'a, 'r>(rule: &'r Derived, text: &'a str) -> impl Iterator<Item = &'a str> + 'r
where
    'a: 'r,
{
    let parse = move |template: &str| {
        let (start, end) = template.split_once("{value}")?;
        text.trim().strip_prefix(start)?.strip_suffix(end)
    };
    std::iter::once(&rule.template)
        .chain(&rule.aliases)
        .filter_map(move |s| parse(s))
        .chain(rule.financial_patterns().into_iter().filter_map(move |s| parse(&s)))
}

// Only the answer is localized. Operands always use canonical decimals.
fn normalize(text: &str, format: Option<AnswerFormat>) -> Option<String> {
    let (group, point) = match format {
        None => return Some(text.to_owned()),
        Some(AnswerFormat::EnUs) => (',', '.'),
        Some(AnswerFormat::DeDe) => ('.', ','),
        Some(AnswerFormat::FrFr) => ('\u{202f}', ','),
    };
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = unsigned.split_once(point).map_or((unsigned, None), |(a, b)| (a, Some(b)));
    let mut parts = whole.split(group);
    let first = parts.next()?;
    if first.is_empty()
        || !first.bytes().all(|b| b.is_ascii_digit())
        || (whole.contains(group) && (first.len() > 3 || first.starts_with('0')))
        || parts.any(|g| g.len() != 3 || !g.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    let mut value = whole.replace(group, "");
    if text.starts_with('-') {
        value.insert(0, '-');
    }
    if let Some(f) = fraction {
        if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        value.push('.');
        value.push_str(f);
    }
    Some(value)
}

impl Arithmetic {
    pub fn configured(rounding: Option<CalculationRounding>, rules: Vec<Derived>) -> Self {
        let mut verifier = Self { rounding, rules, ..Self::default() };
        if verifier.rounding.is_some() || !verifier.rules.is_empty() {
            verifier.info.version = "1.1.0".into();
        }
        if verifier
            .rules
            .iter()
            .any(|r| r.context.is_some() || !r.aliases.is_empty() || r.answer_format.is_some())
        {
            verifier.info.version = "1.2.0".into();
        }
        if verifier.rules.iter().any(|r| r.financial_grammar || r.reconcile.is_some()) {
            verifier.info.version = "1.3.0".into();
        }
        verifier
    }

    fn evaluate(
        &self,
        source: &str,
        question: &str,
        answer: &str,
        receipt: &mut Receipt,
    ) -> Option<(bool, String)> {
        if self.rules.is_empty() {
            let c = if source.trim_start().starts_with('{') {
                serde_json::from_str(source).ok()?
            } else {
                elapsed::month_context(source)?
            };
            return calculate(c, question, answer, self.rounding);
        }
        let mut matches = self.rules.iter().flat_map(|r| captures(r, answer).map(move |v| (r, v)));
        let (rule, candidate) = matches.next()?;
        if matches.next().is_some() || !question.is_empty() {
            return None;
        }
        receipt.notes.extend([rule.left.clone(), rule.right.clone()]);
        if !crate::bound_record::unique(source) {
            return None;
        }
        let doc: serde_json::Value = serde_json::from_str(source).ok()?;
        if let Some(ctx) = &rule.context {
            for (path, expected) in ctx {
                if doc.pointer(path).and_then(serde_json::Value::as_str) != Some(expected.as_str()) {
                    receipt.notes.push(format!("Missing or mismatched context at {path}"));
                    return None;
                }
                receipt.notes.push(format!("Matched context at {path}"));
            }
        }
        let read = |path: &str| {
            let raw = doc.pointer(path)?;
            if rule.operation == "calendar_days" {
                return crate::datetime::local_date(raw.as_str()?);
            }
            match raw {
                serde_json::Value::String(s) => Some(s.clone()),
                serde_json::Value::Number(n) if n.is_i64() || n.is_u64() => Some(n.to_string()),
                _ => None,
            }
        };
        if let Some(checks) = &rule.reconcile {
            let amount = |p: &str| read(p).and_then(|s| decimal(&s));
            for (target, parts) in checks {
                let mut sum = 0_i128;
                for path in parts {
                    let Some(next) = amount(path).and_then(|v| sum.checked_add(v)) else {
                        receipt.notes.push(format!(
                            "Reconciliation: missing or invalid component {path} for {target}"
                        ));
                        return None;
                    };
                    sum = next;
                }
                let Some(total) = amount(target) else {
                    receipt.notes.push(format!("Reconciliation: missing or invalid total {target}"));
                    return None;
                };
                if total != sum {
                    receipt.notes.push(format!(
                        "Reconciliation: {target} is {}, but {} sum to {}",
                        display(total),
                        parts.join(" + "),
                        display(sum)
                    ));
                    return None;
                }
                receipt.notes.push(format!("Reconciled {target} = {} = {}", parts.join(" + "), display(sum)));
            }
        }
        let op = if rule.operation == "calendar_days" { "days" } else { &rule.operation };
        let normalized = normalize(candidate, rule.answer_format)?;
        let candidate = normalized.as_str();
        decimal(candidate)?;
        let c = Calculation { operation: op.into(), left: read(&rule.left)?, right: read(&rule.right)? };
        let (matched, reason) = calculate(c, "", candidate, rule.rounding)?;
        Some((matched, format!("{} and {}: {reason}", rule.left, rule.right)))
    }
}

// Compute the final quantum directly from the fraction, with no intermediate
// floating point or double rounding. SCALE is the exact decimal input scale.
fn quotient(n: i128, d: i128, rounding: Option<CalculationRounding>) -> Option<i128> {
    if d == 0 {
        return None;
    }
    let Some(rule) = rounding else {
        let scaled = n.checked_mul(SCALE)?;
        return (scaled % d == 0).then_some(scaled / d);
    };
    if rule.places > 9 {
        return None;
    }
    let factor = 10_i128.pow(rule.places.into());
    let scaled = n.checked_mul(factor)?;
    let whole = scaled.checked_div(d)?;
    let twice = (scaled % d).unsigned_abs().checked_mul(2)?;
    let tie_up = matches!(rule.mode, RoundingMode::HalfUp) || whole % 2 != 0;
    let bump = twice > d.unsigned_abs() || (twice == d.unsigned_abs() && tie_up);
    let units = if bump { whole.checked_add(n.signum() * d.signum())? } else { whole };
    units.checked_mul(SCALE / factor)
}

fn calculate(
    c: Calculation,
    question: &str,
    answer: &str,
    rounding: Option<CalculationRounding>,
) -> Option<(bool, String)> {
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
    let divide = |n, d| quotient(n, d, rounding);
    let scalar = |n| if rounding.is_some() { divide(n, SCALE) } else { Some(n) };
    let (value, formula) = match op {
        "add" => (scalar(a + b)?, "left + right"),
        "subtract" => (scalar(a - b)?, "left - right"),
        "ratio" => (divide(a, b)?, "left / right"),
        "percent_change" if a > 0 => (divide((b - a) * 100, a)?, "100 × (right - left) / left"),
        "margin" | "discount" if a > 0 && b >= 0 => {
            (divide((a - b) * 100, a)?, "100 × (left - right) / left")
        }
        _ => return None,
    };
    let note = rounding.map(|r| format!(" ({} places, {:?})", r.places, r.mode)).unwrap_or_default();
    let suffix = if percent { "%" } else { "" };
    Some((
        candidate == value,
        format!("{op}: left={}, right={}, {formula} = {}{suffix}{note}", c.left, c.right, display(value)),
    ))
}

impl Verifier for Arithmetic {
    fn info(&self) -> &VerifierInfo {
        &self.info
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
                self.evaluate(&s.text, input.question.as_deref().unwrap_or_default(), &c.text, &mut receipt)
            }
            _ => None,
        };
        let (result, rationale) = match evaluation {
            Some((true, why)) => (EvidenceResult::Supported, why),
            Some((false, why)) => (EvidenceResult::Contradicted, why),
            None if receipt.notes.last().is_some_and(|n| {
                n.starts_with("Missing or mismatched context at ") || n.starts_with("Reconciliation:")
            }) =>
            {
                (EvidenceResult::Unsupported, receipt.notes.last().cloned().unwrap_or_default())
            }
            None => (
                EvidenceResult::Unsupported,
                "Need one in-scope calculation, compatible question and scalar answer with an exact result"
                    .into(),
            ),
        };
        Ok(vec![Evidence {
            verifier_id: ID.into(),
            verifier_version: self.info.version.clone(),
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
