// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

use groundlens::{
    gl_core::Source,
    gl_policy::Decision::{self, *},
    prepare, verify, VerifyRequest,
};
fn req(answer: &str, docs: &[&str]) -> VerifyRequest {
    let mut r = VerifyRequest::new(
        answer,
        docs.iter()
            .enumerate()
            .map(|(i, s)| Source {
                id: i.to_string(),
                text: s.to_string(),
                locator: None,
                provenance: Default::default(),
            })
            .collect(),
    );
    r.policy_yaml = include_str!("../../../policies/groundlens_fields_v1.yaml").into();
    r
}
fn check(a: &str, d: &str, want: Decision) {
    let r = req(a, &[d]);
    let rec = verify(&r).unwrap().content;
    assert_eq!(rec.input_hash, groundlens::gl_record::input_hash(&prepare(&r)).unwrap());
    assert_eq!(rec.outcome.decision, want, "{a} {:?}", rec.graph.evidence);
}
#[test]
fn calendar_and_role() {
    let j = r#"{"created_at":"2024-02-29","resolved_at":"2024-03-01"}"#;
    check("Created on 2024-02-29", j, Pass);
    check("Resolved on 2024-02-29", j, Fail);
    check("Resolved on 2023-02-29", j, Review);
    check("Due date: 2024-02-29", j, Review);
    check("Resolved on 03/01/2024", j, Review);
}
#[test]
fn schedules() {
    let j = r#"{"hours":{"Monday":"22:0-2:0","Tuesday":"0:0-0:0","Wednesday":"10:0-14:0"}}"#;
    check("Monday from 10pm to 2am", j, Pass);
    check("Monday from 10am to 2pm", j, Fail);
    check("Open 12pm to 7pm, Tuesdays from 2pm to 9pm", r#"{"hours":{"Tuesday":"14:0-21:0"}}"#, Review);
    check("Tuesday from 10am to 2pm", j, Review);
    check("Open 10am to 2pm", j, Review);
    check("Happy hour 10am to 2pm on Monday", j, Review);
    check("Open daily from 10am to 2pm", j, Fail);
    check(
        "Open 12 PM to 8 PM from Monday to Thursday, 12 PM to 9 PM on Fridays",
        r#"{"hours":{"Monday":"12:0-20:0","Tuesday":"12:0-20:0","Wednesday":"12:0-20:0","Thursday":"12:0-20:0","Friday":"12:0-21:0"}}"#,
        Pass,
    );
}
#[test]
fn structured_fields() {
    let j = r#"{"status":"Open","attributes":{"WiFi":"paid","OutdoorSeating":false},"business_stars":4.5,"review_stars":3.0}"#;
    check("Status: open", j, Pass);
    check("Average rating of 3.0", j, Fail);
    check("Offers free Wi-Fi", j, Fail);
    check("Does not offer outdoor seating", j, Review);
    check("Offers outdoor seating", j, Fail);
    check("Priority: high", j, Review);
    let mut r = req("Status: open", &[j, r#"{"status":"closed"}"#]);
    assert_eq!(verify(&r).unwrap().content.outcome.decision, Review);
    r.scope.insert("issue".into(), "B".into());
    assert_eq!(verify(&r).unwrap().content.outcome.decision, Review);
    r.sources[1].provenance.insert("issue".into(), "B".into());
    let rec = verify(&r).unwrap().content;
    assert_eq!(rec.outcome.decision, Fail);
    assert_eq!(rec.graph.evidence[0].receipt.source_id.as_deref(), Some("1"));
    assert!(rec.graph.evidence[0].rationale.contains("/status"));
    r.policy_yaml.clear();
    assert!(verify(&r)
        .unwrap()
        .content
        .graph
        .evidence
        .iter()
        .all(|e| e.verifier_id != "groundlens.structured"));
}
#[test]
fn summary_header() {
    let r = req("Here's a 93-word summary of the article: 125 people.", &[]);
    let input = prepare(&r);
    assert_eq!(
        input
            .claims
            .iter()
            .filter(|c| c.kind == groundlens::gl_core::ClaimKind::Numeric)
            .map(|c| c.text.as_str())
            .collect::<Vec<_>>(),
        ["125"]
    );
}
