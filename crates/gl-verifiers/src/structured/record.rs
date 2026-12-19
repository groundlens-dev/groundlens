// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! Resolve only explicitly known JSON pointers. A value in another role
//! (e.g. affectedVersions, related_issue or review_date) is never evidence.
use super::canonical;
use gl_core::{Claim, EvidenceResult as Result, Receipt};
use serde_json::Value;

fn aliases(path: &str) -> &'static [&'static str] {
    match path {
        "/company" => &["/invoice/company"],
        "/currency" => &["/invoice/currency"],
        "/invoice_total" => &["/invoice/total"],
        "/status" => &["/fields/status"],
        "/priority" => &["/fields/priority"],
        "/fixVersions" => &["/fields/fixVersions", "/fix_versions"],
        "/created_at" => &["/fields/created", "/created"],
        "/resolved_at" => &["/fields/resolutiondate", "/resolutiondate"],
        "/updated_at" => &["/fields/updated", "/updated"],
        "/due_date" => &["/fields/duedate", "/duedate"],
        "/closed_at" => &["/fields/closed_at"],
        _ => &[],
    }
}

#[derive(PartialEq)]
enum Observed {
    Scalar(String),
    Categories(std::collections::BTreeSet<String>),
    Versions(std::collections::BTreeSet<String>),
}
impl Observed {
    fn read(path: &str, value: &Value) -> Option<Self> {
        let scalar = match path {
            "/categories" => {
                let items = if let Some(list) = value.as_str() {
                    list.split(',').collect::<Vec<_>>()
                } else {
                    value.as_array()?.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?
                };
                let names: std::collections::BTreeSet<_> =
                    items.iter().map(|s| s.trim().to_lowercase()).collect();
                return (!names.is_empty() && !names.contains("")).then_some(Self::Categories(names));
            }
            "/state" if value.as_str()?.eq_ignore_ascii_case("california") => "ca".into(),
            "/invoice_total" => {
                let amount = if let Some(s) = value.as_str() {
                    s.to_owned()
                } else if value.is_i64() || value.is_u64() {
                    value.to_string()
                } else {
                    return None;
                };
                rust_decimal::Decimal::from_str_exact(&amount).ok()?.normalize().to_string()
            }
            "/currency" => value.as_str()?.trim().to_ascii_uppercase(),
            "/key" => value.as_str()?.trim().to_ascii_uppercase(),
            "/fixVersions" => {
                let mut names = std::collections::BTreeSet::new();
                for entry in value.as_array()? {
                    let name = entry.as_str().or_else(|| entry.get("name")?.as_str())?.trim();
                    if name.is_empty() {
                        return None;
                    }
                    names.insert(name.to_string());
                }
                return Some(Self::Versions(names));
            }
            "/user_message" => gl_text::normalise(value.as_str()?),
            _ => canonical(path, value)?,
        };
        (!scalar.is_empty()).then_some(Self::Scalar(scalar))
    }
    fn supports(&self, claim: &Claim, expected: &str) -> bool {
        match self {
            Self::Categories(names) => expected.split(',').all(|item| {
                let item = item.trim().strip_prefix("and ").unwrap_or(item.trim());
                names.contains(item) || item.split(" and ").all(|v| names.contains(v))
            }),
            Self::Versions(names) => names.contains(expected),
            Self::Scalar(s) if claim.attributes.get("operation").is_some_and(|op| op == "contains") => {
                s.contains(expected)
            }
            Self::Scalar(s) if claim.attributes["path"] == "/attributes/WiFi" && expected == "available" => {
                matches!(s.as_str(), "free" | "paid")
            }
            Self::Scalar(s) => s == expected,
        }
    }
}

pub(super) fn compare(
    records: &[(&String, Value)],
    claim: &Claim,
    path: &str,
    expected: &str,
) -> (Result, String, Receipt) {
    let mut receipt = Receipt { source_id: None, source_span: None, source_text: None, notes: vec![] };
    if path.is_empty() {
        receipt.notes.push("unverified_text".into());
        return (Result::Unsupported, "no field check covers this text".into(), receipt);
    }
    receipt.notes.push(path.to_string());
    if expected.is_empty() {
        return (Result::Unsupported, "ambiguous or qualified statement".into(), receipt);
    }
    if let Some(op @ ("exact_bool" | "review_quote")) = claim.attributes.get("operation").map(String::as_str)
    {
        let [(id, json)] = records else {
            return (Result::Unsupported, "select a single record in scope".into(), receipt);
        };
        if op == "review_quote" {
            return super::reviews::compare(json, id, expected, receipt);
        }
        let Some(value) = json.pointer(path).and_then(Value::as_bool) else {
            return (Result::Unsupported, "missing or non-boolean value".into(), receipt);
        };
        receipt.source_id = Some((*id).clone());
        let result = if value.to_string() == expected { Result::Supported } else { Result::Contradicted };
        return (result, format!("claimed {expected}, found {value} at {path} in {id}"), receipt);
    }
    if records.len() > 1
        && (matches!(path, "/name" | "/address" | "/city" | "/state" | "/categories" | "/business_stars")
            || path.starts_with("/attributes/")
            || path.starts_with("/hours/"))
    {
        return (Result::Unsupported, "select a single business in scope".into(), receipt);
    }
    let mapped = claim.attributes.get("mapped_path").map(String::as_str);
    if let Some(ptr) = mapped {
        receipt.notes.push(format!("mapped from {ptr}"));
        if records.len() != 1 || records[0].1.pointer(ptr).is_none() {
            return (Result::Unsupported, format!("need one record with {ptr}"), receipt);
        }
    }
    let mut matched = None;
    if records.len() > 1 && matches!(path, "/company" | "/invoice_total" | "/currency") {
        return (Result::Unsupported, "select a single invoice in scope".into(), receipt);
    }
    let mut entity = None;
    // Do not assemble one answer from unrelated records.
    if records.len() > 1
        && records.iter().any(|(_, v)| v.get("key").is_some())
        && records.iter().any(|(_, v)| v.get("key").and_then(Value::as_str).is_none())
    {
        return (Result::Unsupported, "incomplete issue identity across records".into(), receipt);
    }
    let mut detail = String::new();
    for (id, json) in records {
        if let Some(key) = json.get("key").and_then(Value::as_str) {
            if entity.is_some_and(|k| k != key) {
                return (Result::Unsupported, "multiple issues in scope".into(), receipt);
            }
            entity = Some(key);
        }
        for pointer in mapped.into_iter().chain(std::iter::once(path)).chain(aliases(path).iter().copied()) {
            let Some(mut value) = json.pointer(pointer) else { continue };
            let mut actual = pointer.to_string();
            let projected;
            if Some(pointer) == mapped && claim.attributes.contains_key("local_date") {
                let Some(day) = value.as_str().and_then(crate::datetime::local_date) else {
                    return (Result::Unsupported, format!("invalid local date at {pointer}"), receipt);
                };
                projected = Value::String(day);
                value = &projected;
            }
            if matches!(path, "/status" | "/priority") && value.is_object() {
                value = &value["name"];
                actual.push_str("/name");
            }
            let Some(normalized) = Observed::read(path, value) else {
                return (Result::Unsupported, format!("invalid or ambiguous {actual} in {id}"), receipt);
            };
            let same = normalized.supports(claim, expected);
            // Check agreement on the value, not just agreement on the verdict.
            if let Some((_, prior, _, _)) = &matched {
                if prior != &normalized {
                    return (Result::Unsupported, "conflicting records or aliases".into(), receipt);
                }
            } else {
                matched = Some((same, normalized, (*id).clone(), actual.clone()));
                detail = if path == "/user_message" {
                    format!("quote comparison in {id}")
                } else {
                    format!("claimed {expected}, found {value} at {actual} in {id}")
                };
            }
        }
    }
    let Some((same, _, source_id, actual)) = matched else {
        return (Result::Unsupported, "missing field in scoped records".into(), receipt);
    };
    receipt.source_id = Some(source_id);
    if actual != path {
        receipt.notes.push(actual)
    }
    let result = if same {
        Result::Supported
    } else if path == "/categories" {
        detail.push_str(", category not established by the supplied list");
        Result::Unsupported
    } else if claim.attributes.get("operation").is_some_and(|op| op == "literal_only") {
        detail.push_str(", ambiguous expression");
        Result::Unsupported
    } else {
        Result::Contradicted
    };
    (result, detail, receipt)
}
