// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! Closed vocabulary for record claims. Everything outside the matched spans
//! stays visible as unverified text, even when it contains a matching number.
use super::{field, qualified, ID};
use gl_core::{Claim, ClaimKind, Span};
use regex::Regex;
use std::sync::LazyLock;

pub(super) fn labels(answer: &str) -> Vec<Claim> {
    // A separator belongs to the label only between tokens. Preserve literal
    // punctuation and stop before the next sentence or explicit predicate.
    static LABEL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
        r"(?i)\b(?:(?:(?:the |this |el |la )?(?:(?:issue|ticket)(?:'s|’s)? )?(?:current )?(?<key>status|priority|payment_status|company|empresa|estado|prioridad)\s*(?:[:=]|is\b|was\b|es\b)\s*",
        r"(?<value>[\w-]+(?:(?:['’]| */ *|:\s*| +)[\w-]+)*))|",
        r"(?:(?:the |this )?(?:issue|ticket) has (?<priority>[\w-]+(?:(?::\s*| +)[\w-]+)*) priority)|",
        r"(?:(?:the |this )?(?:issue key|ticket key|issue id|ticket id|issue|ticket|key|clave)\s*(?:[:=]|is\b|es\b)\s*(?<issue>[a-z][a-z0-9_]*-[0-9]+)))\b"
    )).unwrap()
    });
    // Version names are opaque identifiers. Do not compare their digits or
    // collapse a version to a floating point number.
    static VERSION: LazyLock<Regex> = LazyLock::new(|| {
        let token = r"(?:\([^()\n]{1,48}\)|[\w+/-]+(?:\.[\w+-]+)*)";
        let name = format!(r"{token}(?: +{token}){{0,5}}");
        Regex::new(&format!(r"(?i)(?:(?:\b(?:the )?(?:fix ?versions?(?: list)?|list of fix versions|versión de corrección)\s*(?:contains\b|includes\b|is\b|es\b|[:=])\s*|\bfixed in (?:version )?)(?<v>{name})|(?<pre>{name}) appears in the list of fix versions\b)")).unwrap()
    });
    static QUOTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r#"(?i)\b(?<verb>(?:the )?user (?:wrote|said)|el usuario (?:escribió|dijo)|(?:the )?message (?:contains|mentions)|el mensaje (?:contiene|menciona))\s*:?\s*(?:“(?<curly>[^”]+)”|"(?<straight>[^"]+)"|«(?<angle>[^»]+)»)"#
    ).unwrap()
    });
    static STATE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:the |this )?(?:ticket|issue) is (?:currently )?(open|in progress|closed|resolved|done|reopened|pending|blocked)\b").unwrap()
    });
    static INVOICE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?i)\b(?:the invoice total|invoice[ _]total|el total de la factura|total de la factura)\s*(?:[:=]|is\b|was\b|es\b)\s*(-?[0-9]+(?:\.[0-9]+)?) +([a-z]{3})\b"
    ).unwrap()
    });
    let mut out = vec![];
    for c in INVOICE.captures_iter(answer) {
        let number = rust_decimal::Decimal::from_str_exact(&c[1])
            .ok()
            .map(|n| n.normalize().to_string())
            .unwrap_or_default();
        let m = c.get(0).unwrap();
        out.push(named(answer, m, "invoice_total", number));
        out.push(named(answer, m, "currency", c[2].to_ascii_uppercase()));
    }
    for c in STATE.captures_iter(answer) {
        out.push(named(answer, c.get(0).unwrap(), "status", c[1].to_lowercase()));
    }
    for c in QUOTE.captures_iter(answer) {
        let text = c.name("curly").or_else(|| c.name("straight")).or_else(|| c.name("angle")).unwrap();
        let mut claim = field(c.get(0).unwrap(), "/user_message", gl_text::normalise(text.as_str()), ID);
        let verb = c["verb"].to_lowercase();
        if verb.contains("message") || verb.contains("mensaje") {
            claim.attributes.insert("operation".into(), "contains".into());
        }
        out.push(claim);
    }
    let bounded = super::clauses::labels(answer);
    let context = super::clauses::guard_text(answer);
    for c in LABEL.captures_iter(&bounded) {
        let m = c.get(0).unwrap();
        let (key, value) = if let Some(v) = c.name("issue") {
            ("key", v.as_str().to_ascii_uppercase())
        } else if let Some(v) = c.name("priority") {
            ("priority", v.as_str().to_lowercase())
        } else {
            let key = match c["key"].to_lowercase().as_str() {
                "status" | "estado" => "status",
                "payment_status" => "payment_status",
                "company" | "empresa" => "company",
                _ => "priority",
            };
            (key, c["value"].to_lowercase())
        };
        out.push(named(&context, m, key, value));
    }
    for c in VERSION.captures_iter(answer) {
        let v = c.name("v").or_else(|| c.name("pre")).unwrap();
        out.push(named(answer, c.get(0).unwrap(), "fixVersions", v.as_str().into()));
    }
    out
}

fn named(answer: &str, m: regex::Match<'_>, key: &str, mut value: String) -> Claim {
    static JOIN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(and|but|or|if|unless|because|with|except|also|y|pero|aunque|not|never|possibly|probably|maybe|may|might|no|nunca|quizás)\b").unwrap()
    });
    let tail = &answer[m.end()..];
    static CONDITIONAL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(or|either|unless|si|o|excepto|perhaps|possibly|probably|maybe|another|other|otro|otra)\b").unwrap()
    });
    let split = ['.', '!', '?', ';', '\n'];
    if qualified(answer, m)
        || CONDITIONAL.is_match(answer[..m.start()].rsplit(split).next().unwrap_or(""))
        || CONDITIONAL.is_match(tail.split(split).next().unwrap_or(""))
        || tail.starts_with(['/', ':', '+'])
        || tail.strip_prefix('.').is_some_and(|s| s.starts_with(char::is_alphanumeric))
    {
        value.clear();
    }
    // Labels such as "Not Evaluated" may be real enum values. Only an
    // exact match resolves them. Otherwise the wording may be a negation.
    // A slash can also separate alternatives, e.g. Open/Closed.
    let literal_only = JOIN.is_match(&value) || (key == "status" && value.contains('/'));
    let mut claim = field(m, &format!("/{key}"), value, ID);
    if literal_only {
        claim.attributes.insert("operation".into(), "literal_only".into());
    }
    claim
}

/// Ignore punctuation and narrow grammatical glue between adjacent fields.
/// In particular, never let a bare number cover its surrounding assertion.
pub(super) fn coverage(answer: &str, claims: &mut Vec<Claim>) {
    claims.sort_by_key(|c| c.span);
    let mut end = 0;
    let mut gaps = vec![];
    for c in claims.iter() {
        if end < c.span.start {
            gap(answer, end, c.span.start, true, &mut gaps);
        }
        end = end.max(c.span.end);
    }
    gap(answer, end, answer.len(), false, &mut gaps);
    claims.extend(gaps);
}
fn gap(answer: &str, start: usize, end: usize, before_field: bool, gaps: &mut Vec<Claim>) {
    let raw = &answer[start..end];
    let trimmed = raw.trim_matches(|c: char| c.is_whitespace() || matches!(c, '.' | ',' | ';' | ':' | '!'));
    if trimmed.is_empty() {
        return;
    }
    let glue = trimmed.to_lowercase();
    if before_field
        && !raw.contains(['.', '!', '?'])
        && (matches!(
            glue.as_str(),
            "open"
                | "open from"
                | "opens"
                | "from"
                | "it is open"
                | "the restaurant is open"
                | "the business is open"
                | "the issue was"
                | "the ticket was"
                | "the issue is"
                | "the ticket is"
                | "the restaurant"
                | "it"
                | "they"
                | "the business"
        ) || start > 0 && matches!(glue.as_str(), "and" | "y"))
    {
        return;
    }
    let base = start + raw.find(trimmed).unwrap();
    for (delta, part) in super::clauses::residual(trimmed) {
        let trimmed = part.trim();
        if trimmed.is_empty() {
            continue;
        }
        let offset = base + delta + part.len() - part.trim_start().len();
        gaps.push(Claim {
            id: String::new(),
            kind: ClaimKind::Statement,
            text: trimmed.into(),
            span: Span::new(offset, offset + trimmed.len()),
            attributes: [
                ("channel".into(), ID.into()),
                ("path".into(), String::new()),
                ("expected".into(), String::new()),
            ]
            .into(),
        });
    }
}
