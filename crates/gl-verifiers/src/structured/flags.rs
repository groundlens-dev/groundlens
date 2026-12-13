// SPDX-License-Identifier: Apache-2.0

//! Explicit paths are case sensitive. Prose needs an unambiguous schema
//! mapping. Never search for a boolean by leaf name across unrelated roles.
use super::{field, qualified, ID};
use gl_core::Claim;
use regex::Regex;
use std::sync::LazyLock;

pub(super) fn extract(text: &str, claims: &mut Vec<Claim>) {
    static PATH: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?m)(?:^|[.!;]\s+)(?<all>(?<key>[a-zA-Z_][\w-]*(?:\.[a-zA-Z_][\w-]*)+) *(?:[:=]| is ) *(?<value>true|false))\b"
    ).unwrap()
    });
    for c in PATH.captures_iter(text) {
        let m = c.name("all").unwrap();
        let tail = text[m.end()..].trim_start();
        if !(tail.is_empty() || tail.starts_with(['.', ';', '!']))
            || tail.strip_prefix('.').is_some_and(|s| s.starts_with(char::is_alphanumeric))
        {
            continue;
        }
        let path = format!("/{}", c["key"].replace('.', "/"));
        let mut f = field(m, &path, c["value"].into(), ID);
        f.attributes.insert("operation".into(), "exact_bool".into());
        claims.push(f);
    }
    static STYLE: LazyLock<Regex> = LazyLock::new(|| {
        let noun = r"(?:ambiance|ambience|atmosphere|vibe|setting)";
        let term = r"(?:casual|trendy|romantic|intimate|upscale|classy|hipster|touristy|divey)";
        let pair = format!(r"{term}(?: and {term})?");
        Regex::new(&format!(
            r"(?i)\b(?:(?:the )?{noun} is (?:described as )?(?<post>{pair})|(?<pre>{pair}) {noun})\b"
        ))
        .unwrap()
    });
    static GUARD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r#"(?i)\b(?:non|less|neither|or|could|reviews?|reviewers?|customers?|according|guests?|said|felt|think|seems?|reported|mentions?|patrons?|some|others|perhaps|possibly|probably|more|rather|previously|formerly|other|another|was|would|should)\b|[?"“”]"#
    ).unwrap()
    });
    for c in STYLE.captures_iter(text) {
        let m = c.get(0).unwrap();
        let boundary = ['.', '!', ';', '\n'];
        let before = text[..m.start()].rsplit(boundary).next().unwrap_or("");
        let after = text[m.end()..].split(boundary).next().unwrap_or("");
        if before.ends_with(['-', '‑', '–'])
            || qualified(text, m)
            || GUARD.is_match(before)
            || GUARD.is_match(after)
        {
            continue;
        }
        let terms = c.name("post").or_else(|| c.name("pre")).unwrap().as_str().to_lowercase();
        for term in terms.split(" and ") {
            let path = format!("/attributes/Ambience/{term}");
            let mut f = field(m, &path, "true".into(), ID);
            f.attributes.insert("operation".into(), "exact_bool".into());
            claims.push(f);
        }
    }
}
