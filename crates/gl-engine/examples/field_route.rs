// SPDX-License-Identifier: Apache-2.0

//! Offline routing simulation. One JSON VerifyRequest per line, one plan per
//! answer. The caller retains the original question, answer and sources.
//! Never send an isolated fragment to a judge without that context.
use groundlens::{
    gl_core::EvidenceResult,
    gl_policy::Decision,
    gl_verifiers::{datetime, structured},
    prepare, verify, VerifyRequest,
};
use serde_json::{json, Value};
use std::io::BufRead;

fn plan(mut request: VerifyRequest) -> groundlens::gl_core::Result<Value> {
    request.policy_yaml = include_str!("../../../policies/groundlens_fields_v1.yaml").into();
    let input = prepare(&request);
    let content = verify(&request)?.content;
    // A phrase may assert several fields. Count it once and require
    // support for every component before crediting that span.
    let mut spans = std::collections::BTreeMap::new();
    let mut contradiction = false;
    let mut unresolved = vec![];
    let claims: std::collections::BTreeMap<_, _> = input.claims.iter().map(|c| (&c.id, c)).collect();
    for e in &content.graph.evidence {
        if !matches!(e.verifier_id.as_str(), structured::ID | datetime::ID) {
            continue;
        }
        let span = claims[&e.claim_id].span;
        let supported = spans.entry((span.start, span.end)).or_insert(true);
        *supported &= e.result == EvidenceResult::Supported;
        match e.result {
            EvidenceResult::Supported => {}
            EvidenceResult::Contradicted => contradiction = true,
            _ => {
                let c = claims[&e.claim_id];
                unresolved.push(json!({"claim":c.id, "span":c.span, "text":c.text, "reason":e.rationale}));
            }
        }
    }
    let supported = spans.values().filter(|v| **v).count();
    let total = spans.len();
    let route = match content.outcome.decision {
        Decision::Fail if contradiction => "reject",
        Decision::Pass if supported > 0 && supported == total && unresolved.is_empty() => "accept",
        _ => "escalate",
    };
    Ok(json!({"route":route, "projected_calls":usize::from(route=="escalate"),
        "coverage":{"supported_spans":supported,"total_spans":total,
            "ratio":(total>0).then(|| supported as f64/total as f64)},
        "normalized_answer":input.answer, "unresolved":unresolved,
        "decision":content.outcome.decision, "evidence":content.graph.evidence}))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in std::io::stdin().lock().lines() {
        println!("{}", plan(serde_json::from_str(&line?)?)?);
    }
    Ok(())
}

#[test]
fn one_route_for_the_whole_answer() {
    let run = |answer: &str| {
        let r = serde_json::from_value(json!({"answer":answer,"sources":[
            {"id":"ticket", "text":r#"{"status":"Open","priority":"Low"}"#,"provenance":{}}
        ]}))
        .unwrap();
        plan(r).unwrap()
    };
    assert_eq!(run("Status: Open and priority: Low.")["route"], "accept");
    assert_eq!(run("Status: Open and priority: High.")["route"], "reject");
    let pending = run("Status: Open. The client approved it. A refund was issued.");
    assert_eq!(pending["unresolved"].as_array().unwrap().len(), 2);
    assert_eq!(pending["projected_calls"], 1);
    assert_eq!(run("No field was checked.")["route"], "escalate");
}

#[test]
fn coverage_counts_shared_spans_once_and_cannot_override_gaps() {
    let run = |answer: &str| {
        plan(serde_json::from_value(json!({"answer":answer,"sources":[{"id":"a","text":r#"{"invoice_total":120,"currency":"EUR"}"#,"provenance":{}}]})).unwrap()).unwrap()
    };
    let a = run("The invoice total is 120 EUR. Payment was authorized.");
    assert_eq!(a["coverage"]["ratio"], 0.5);
    assert_eq!(a["route"], "escalate");
    let b = run("The invoice total is 120 USD.");
    assert_eq!(b["coverage"]["ratio"], 0.0);
    assert_eq!(b["route"], "reject");
}
