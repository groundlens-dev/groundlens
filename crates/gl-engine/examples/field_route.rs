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
    let mut checked = false;
    let mut contradiction = false;
    let mut unresolved = vec![];
    let claims: std::collections::BTreeMap<_, _> = input.claims.iter().map(|c| (&c.id, c)).collect();
    for e in &content.graph.evidence {
        if !matches!(e.verifier_id.as_str(), structured::ID | datetime::ID) {
            continue;
        }
        match e.result {
            EvidenceResult::Supported => checked = true,
            EvidenceResult::Contradicted => contradiction = true,
            _ => {
                let c = claims[&e.claim_id];
                unresolved.push(json!({"claim":c.id, "span":c.span, "text":c.text, "reason":e.rationale}));
            }
        }
    }
    let route = match content.outcome.decision {
        Decision::Fail if contradiction => "reject",
        Decision::Pass if checked && unresolved.is_empty() => "accept",
        _ => "escalate",
    };
    Ok(json!({"route":route, "projected_calls":usize::from(route=="escalate"),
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
