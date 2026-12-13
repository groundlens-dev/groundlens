// SPDX-License-Identifier: Apache-2.0

//! A direct quotation establishes what one reviewer said. It does not
//! establish the truth of the quoted claims or a consensus.
use super::{field, ID};
use gl_core::{Claim, EvidenceResult, Receipt};
use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

pub(super) fn extract(text: &str, claims: &mut Vec<Claim>) {
    static QUOTE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r#"(?i)\b(?<who>(?:one|a) (?:reviewer|customer|guest)|(?:some |many |all )?(?:reviewers|customers|guests)) (?:wrote|said|stated|commented|reported|noted)[:,]?\s*(?:"(?<plain>[^"]+)"|“(?<curly>[^”]+)”|«(?<angle>[^»]+)»)"#
    ).unwrap()
    });
    for c in QUOTE.captures_iter(text) {
        let m = c.get(0).unwrap();
        let who = c["who"].to_lowercase();
        let quote = c.name("plain").or_else(|| c.name("curly")).or_else(|| c.name("angle")).unwrap();
        let value = if who.starts_with("one ") || who.starts_with("a ") {
            gl_text::normalise(quote.as_str())
        } else {
            String::new()
        };
        let mut f = field(m, "/review_info", value, ID);
        f.attributes.insert("operation".into(), "review_quote".into());
        claims.push(f);
    }
    // An attributed paraphrase is not a direct assertion about the
    // business. Preserve it for review rather than scoring embedded facts.
    static INDIRECT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
        r"(?i)\b(?:(?:(?:one|a|another|some|many|all|several) )?(?:reviewers?|customers?|guests?|patrons?|diners?|users?|visitors?) ",
        r"(?:have |has )?(?:say|says|said|wrote|state[ds]?|commented|reported|note[ds]?|mentioned|praise[ds]?|complain(?:ed)?|describe[ds]?|found|felt|think|appreciate[ds]?|enjoyed|loved)",
        r"|according to (?:the )?(?:customer )?reviews?)\b[^.!?\n]*"
    )).unwrap()
    });
    for m in INDIRECT.find_iter(text) {
        if claims.iter().any(|c| c.attributes["path"] == "/review_info" && c.span.start == m.start()) {
            continue;
        }
        let mut claim = field(m, "/review_info", String::new(), ID);
        claim.attributes.insert("operation".into(), "reported_opinion".into());
        claims.push(claim);
    }
}

pub(super) fn compare(
    json: &Value,
    id: &str,
    expected: &str,
    mut receipt: Receipt,
) -> (EvidenceResult, String, Receipt) {
    if let Some(reviews) = json.get("review_info").and_then(Value::as_array) {
        for (i, review) in reviews.iter().enumerate() {
            let Some(text) = review.get("review_text").and_then(Value::as_str) else { continue };
            let text = gl_text::normalise(text);
            if text == expected
                || (expected.split_whitespace().count() >= 4
                    && expected.ends_with(['.', '!', '?'])
                    && text.match_indices(expected).any(|(start, _)| {
                        let left = &text[..start];
                        let right = &text[start + expected.len()..];
                        (left.is_empty()
                            || (left.ends_with(char::is_whitespace)
                                && left.trim_end().ends_with(['.', '!', '?'])))
                            && (right.is_empty() || right.starts_with(char::is_whitespace))
                    }))
            {
                let path = format!("/review_info/{i}/review_text");
                receipt.notes.push(path.clone());
                receipt.source_id = Some(id.into());
                return (EvidenceResult::Supported, format!("direct quote at {path} in {id}"), receipt);
            }
        }
    }
    (EvidenceResult::Unsupported, "no complete quote in a single supplied review".into(), receipt)
}
