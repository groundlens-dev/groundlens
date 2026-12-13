// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! Local boundaries for field extraction. Never replace the answer used
//! for qualification, source scope, coverage, or the signed input.
use regex::Regex;
use std::{borrow::Cow, sync::LazyLock};

/// Stop greedy enum values before a second explicit predicate.
/// Preserve byte offsets. Quotes are extracted from the original. Do not split ordinary names
/// such as "Research and Development" or infer a missing subject.
pub(super) fn labels(text: &str) -> Cow<'_, str> {
    static NEXT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
        r"(?i)\s+(and|y)\s+(?:(?:the |this |el |la )?(?:(?:issue|ticket)(?:'s|’s)? )?(?:current )?",
        r"(?:status|priority|payment_status|company|empresa|estado|prioridad|invoice total|total de la factura|ticket id|issue id|issue key|ticket key)\s*(?:[:=]|is\b|was\b|es\b)",
        r"|(?:created|resolved|updated|last updated) on\b",
        r"|(?:the )?(?:payment|refund|delivery) (?:has been|is|was)\b",
        r"|(?:the )?(?:manager|client|customer|owner) (?:approved|signed|authorized|confirmed)\b",
        r"|(?:el )?(?:pago|reembolso) (?:ha sido|fue|está)\b)"
    )).unwrap()
    });
    let mut masked = Cow::Borrowed(text);
    for c in NEXT.captures_iter(text) {
        let join = c.get(1).unwrap();
        masked.to_mut().replace_range(join.range(), &",".repeat(join.len()));
    }
    masked
}

/// Split remaining unverified prose for attribution only. No clause can
/// become supported through this operation. Keep quoted material together.
pub(super) fn residual(text: &str) -> Vec<(usize, &str)> {
    static BORDER: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"(?i)[.!;?]\s+|\n+|\s+(?:and|but|y|pero)\s+",
            r"(?:(?:the|a|an|el|la|un|una)\s+\w+\s+\w+|(?:it|they|he|she)\s+\w+|",
            r"offers|serves|provides|accepts|has|is|ofrece|sirve|tiene)\b"
        ))
        .unwrap()
    });
    if text.contains(['"', '“', '”', '«', '»']) {
        return vec![(0, text)];
    }
    let mut parts = vec![];
    let mut start = 0;
    for m in BORDER.find_iter(text) {
        let boundary = if m.as_str().starts_with(char::is_whitespace) {
            m.start()
        } else {
            // Avoid splitting decimal numbers and common abbreviations.
            let prefix = &text[..=m.start()];
            if ["Mr.", "Mrs.", "Dr.", "St.", "e.g.", "i.e."].iter().any(|s| prefix.ends_with(s)) {
                continue;
            }
            m.start() + 1
        };
        if boundary > start {
            parts.push((start, &text[start..boundary]));
            start = boundary;
        }
    }
    parts.push((start, &text[start..]));
    parts
}

/// "Closed" in a separate explicit status label is an enum, not a
/// qualification of a sibling field. Keep all other guards in scope.
pub(super) fn guard_text(text: &str) -> Cow<'_, str> {
    static ENUM: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(?:status|estado)\s*(?:[:=]|is\b|es\b)\s*(closed)\b").unwrap());
    let mut masked = Cow::Borrowed(text);
    for c in ENUM.captures_iter(text) {
        masked.to_mut().replace_range(c.get(1).unwrap().range(), "      ");
    }
    masked
}
