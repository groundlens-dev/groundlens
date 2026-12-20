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
    r.policy_yaml = "groundlens_fields_v1".into();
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
    check("Does not offer outdoor seating", j, Pass);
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

#[test]
fn values_in_other_roles_are_not_evidence() {
    let source = r#"{"key":"QA-10","related_issue":"QA-20","fields":{"fixVersions":[{"name":"2.8.1 (rev.??)"}],"versions":[{"name":"2.8.2"}],"priority":{"name":"P2: Important"},"status":{"name":"Open"}}}"#;
    check("The fixVersions list contains 2.8.1 (rev.??).", source, Pass);
    check("2.8.2 appears in the list of fix versions.", source, Fail);
    check("This ticket is QA-20.", source, Fail);
    check("Issue key: QA-10.", source, Pass);
    check("The issue has P2: Important priority.", source, Pass);
    check("The current status is Open.", source, Pass);
    check("The ticket is closed.", source, Fail);
    check("Status: open and payment is authorized.", source, Review);
    let r = req("Priority: P2: Important.", &[source]);
    let e = &verify(&r).unwrap().content.graph.evidence[0];
    assert_eq!(e.receipt.notes, ["/priority", "/fields/priority/name"]);
}
#[test]
fn aliases_conflicts_and_unrelated_issues() {
    check("Status: Closed.", r#"{"status":"Open","fields":{"status":{"name":"Closed"}}}"#, Review);
    check("Fix version: 3.2.", r#"{"fixVersions":[]}"#, Fail);
    check("Fix version: 3.2.", r#"{"fixVersions":[{}]}"#, Review);
    check("Fix version: 3.2.", r#"{"versions":["3.2"]}"#, Review);
    let r = req(
        "Status: Open. Priority: High.",
        &[r#"{"key":"A-1","status":"Open"}"#, r#"{"key":"A-2","priority":"High"}"#],
    );
    assert_eq!(verify(&r).unwrap().content.outcome.decision, Review);
}
#[test]
fn record_coverage_keeps_the_unchecked_fragment() {
    let source =
        r#"{"fields":{"created":"2025-03-01T11:00:00.000+0000","resolutiondate":"2025-03-04T22:30:00Z"}}"#;
    check("The resolution date was 2025-03-01.", source, Fail);
    check("La fecha de resolución fue 2025-03-04.", source, Pass);
    check("Created on 2025-03-01.", source, Pass);
    check("Created on 2025-03-01.", r#"{"created_at":"2025-03-01T23:30:00-03:00"}"#, Review);
    let r = req("Created on 2025-03-01. The client approved it.", &[source]);
    let result = verify(&r).unwrap().content;
    assert_eq!(result.outcome.decision, Review);
    let gap = result.graph.evidence.iter().find(|e| e.receipt.notes == ["unverified_text"]).unwrap();
    let input = prepare(&r);
    let claim = input.claims.iter().find(|c| c.id == gap.claim_id).unwrap();
    assert_eq!(&input.answer[claim.span.start..claim.span.end], "The client approved it");
}
#[test]
fn reported_speech_is_distinct_from_action() {
    let j = r#"{"user_message":"\nStatus: closed. Can you book tomorrow?","status":"Open"}"#;
    check("The user wrote “\nStatus: closed. Can you book tomorrow?”.", j, Pass);
    check("The message contains “tomorrow”.", j, Pass);
    check("The message contains “tomorrow”. The appointment is confirmed.", j, Review);
    check("El mensaje contiene «mañana».", r#"{"user_message":"Pídeme cita mañana"}"#, Pass);
    check("La cita está confirmada para mañana.", r#"{"user_message":"Pídeme cita mañana"}"#, Review);
}
#[test]
fn invoice_role_currency_and_partial_coverage() {
    let j = r#"{"invoice":{"company":"Acme","total":"120.00","currency":"EUR"},"other_total":900,"supplier":"Other"}"#;
    check("Company: Acme. The invoice total is 120 EUR.", j, Pass);
    check("Company: Other. The invoice total is 120 EUR.", j, Fail);
    check("The invoice total is 120 USD.", j, Fail);
    check("The invoice total is 900 EUR.", j, Fail);
    check("The invoice total is 120 EUR and payment has been authorized.", j, Review);
    check("The invoice total is 120 EUR.", r#"{"invoice_total":120}"#, Review);
}

#[test]
fn refuse_to_guess_qualified_values_and_preserve_unrecognized_text() {
    let doc = r#"{"status":"Open","fields":{"created":"2025-03-26"}}"#;
    check("The status is not Closed.", doc, Review);
    check("Status: Open. It has been archived.", doc, Review);
    check("The status is Open. Created on 2025-03-26.", doc, Pass);
    check("The status is Open. Created on 2025-03-27.", doc, Fail);
    check("No information about this claim.", doc, Review);
    check("It is open. Created on 2025-03-26.", doc, Review);
}

#[test]
fn negative_enum_names_must_match_literally() {
    check("Priority: Not Evaluated.", r#"{"priority":"Not Evaluated"}"#, Pass);
    check("Priority: Not Evaluated.", r#"{"priority":"Medium"}"#, Review);
}

#[test]
fn coordinated_fields_keep_separate_receipts_and_context() {
    let j = r#"{"status":"Closed","priority":"High","company":"Research and Development"}"#;
    check("Status: Closed and priority: High.", j, Pass);
    check("Priority: High and status: Closed.", j, Pass);
    check("Estado: Closed y prioridad: High.", j, Pass);
    check("Company: Research and Development.", j, Pass);
    check("Status: Closed and priority: Low.", j, Fail);
    check("If status is Open and priority is Low, call me.", j, Review);
    check("Si estado es Open y prioridad es Low, avísame.", j, Review);
    check("Status: Open and priority: Low?", j, Review);
    check("Status: Open or priority: Low.", j, Review);
    check("Status: Closed and priority: High. The client approved it.", j, Review);
    check(
        "The user wrote “Status: Open and priority: Low”.",
        r#"{"status":"Closed","priority":"High","user_message":"Status: Open and priority: Low"}"#,
        Pass,
    );
}

#[test]
fn unresolved_clauses_remain_individually_locatable() {
    let r = req(
        "Estado: Open y prioridad: High. María aprobó el cambio. The owner signed and the client paid.",
        &[r#"{"status":"Open","priority":"High"}"#],
    );
    let input = prepare(&r);
    let result = verify(&r).unwrap().content;
    assert_eq!(result.outcome.decision, Review);
    let mut gaps = vec![];
    for c in &input.claims {
        if c.attributes.get("channel").is_none_or(|id| id != "groundlens.structured") {
            continue;
        }
        assert_eq!(c.text, input.answer[c.span.start..c.span.end]);
        let ev = result
            .graph
            .evidence
            .iter()
            .find(|e| e.claim_id == c.id && e.verifier_id == "groundlens.structured")
            .unwrap();
        if c.attributes["path"].is_empty() {
            assert_eq!(ev.receipt.notes, ["unverified_text"]);
            gaps.push(c.text.as_str());
        } else {
            assert_eq!(ev.result, groundlens::gl_core::EvidenceResult::Supported);
        }
    }
    assert_eq!(gaps, ["María aprobó el cambio.", "The owner signed", "and the client paid"]);
}

#[test]
fn keep_a_verified_field_when_an_action_follows() {
    let r = req("Status: Open and payment has been authorized.", &[r#"{"status":"Open"}"#]);
    let content = verify(&r).unwrap().content;
    assert_eq!(content.outcome.decision, Review);
    let claims = prepare(&r).claims;
    let fields = claims
        .iter()
        .filter(|c| c.attributes.contains_key("channel"))
        .map(|c| c.text.as_str())
        .collect::<Vec<_>>();
    assert_eq!(fields, ["Status: Open", "and payment has been authorized"]);
    check("Status: Open and payment has been authorized.", r#"{"status":"Closed"}"#, Fail);
}

#[test]
fn business_hours_and_reservations_have_exact_receipts() {
    for (answer, doc, verifier, path) in [
        (
            "Open 7:00 AM to 10:30 PM every day.",
            r#"{"hours":{"Monday":"7:0-10:30"}}"#,
            "groundlens.datetime",
            "/hours/Monday",
        ),
        (
            "They accept reservations.",
            r#"{"attributes":{"RestaurantsReservations":false}}"#,
            "groundlens.structured",
            "/attributes/RestaurantsReservations",
        ),
    ] {
        let rec = verify(&req(answer, &[doc])).unwrap().content;
        assert_eq!(rec.outcome.decision, Fail);
        assert!(rec.graph.evidence.iter().any(|e| e.verifier_id == verifier
            && e.result == groundlens::gl_core::EvidenceResult::Contradicted
            && e.receipt.notes[0] == path));
    }
    check("Monday 7:00 AM to 10:30 AM", r#"{"hours":{"Monday":"7:0-10:30"}}"#, Pass);
}
#[test]
fn business_description_requires_every_assertion() {
    let j = r#"{"name":"Harbor Grill","address":"22 Main St","city":"Portland","state":"OR","categories":"Seafood, Restaurants, Bars","attributes":{"RestaurantsReservations":false,"BusinessParking":{"lot":true},"OutdoorSeating":true},"business_stars":4.5}"#;
    let a="Harbor Grill is located at 22 Main St, Portland, OR. It is categorized under Seafood and Bars. They do not accept reservations. It has a parking lot. It has a rating of 4.5 stars.";
    check(a, j, Pass);
    check(&a.replace("Portland", "Salem"), j, Fail);
    check(&a.replace("Harbor Grill", "Harbor Cafe"), j, Review);
    check(&a.replace("22 Main St", "22 Broadway"), j, Review);
    check(&a.replace("Seafood", "Food"), j, Review);
    check(&format!("{a} The service is outstanding."), j, Review);
    check("They don't accept reservations.", j, Pass);
    check("Reservations are not accepted.", j, Pass);
    check("Outdoor seating is not available.", j, Fail);
    check("They may accept reservations.", j, Review);
    check("They do not accept reservations on Sundays.", j, Review);
    check("They accept reservations.", r#"{"attributes":{"RestaurantsReservations":null}}"#, Review);
    check("Categories include Seafood and Bars.", r#"{"categories":["Seafood","Bars"]}"#, Pass);
    check("It is located in Portland, OR.", j, Pass);
    check("The restaurant is located in Goleta, California.", r#"{"city":"Goleta","state":"CA"}"#, Pass);
    let r = req(a, &[j, j]);
    assert_eq!(verify(&r).unwrap().content.outcome.decision, Review);
}

#[test]
fn location_modifiers_and_amenity_lists() {
    let source = r#"{"city":"Portland","state":"OR","address":"22 Main St, Ste B","attributes":{"WiFi":"paid","OutdoorSeating":true,"RestaurantsReservations":false,"BusinessParking":{"street":true,"garage":false}}}"#;
    check("It is located in downtown Portland, OR.", source, Review);
    check("Located in the heart of Portland, OR.", source, Review);
    check("Located at 22 Main St, Ste B, in Portland, OR.", source, Pass);
    check("They offer outdoor seating, WiFi and street parking.", source, Pass);
    check("They offer outdoor seating, WiFi and garage parking.", source, Fail);
    check("They offer outdoor seating, free WiFi and street parking.", source, Fail);
    check("They offer outdoor seating and reservations.", source, Fail);
    check("They offer outdoor seating and live music.", source, Review);
    check("They offer WiFi.", r#"{"attributes":{"WiFi":null}}"#, Review);
    check("They offer WiFi.", r#"{"attributes":{"WiFi":"no"}}"#, Fail);
}

#[test]
fn boolean_paths_are_typed_and_scoped() {
    let j = r#"{"billing":{"email":{"enabled":false}},"alerts":{"email":{"enabled":true}}}"#;
    check("billing.email.enabled: false. alerts.email.enabled: true.", j, Pass);
    check("billing.email.enabled = true.", j, Fail);
    check("email.enabled: true.", j, Review);
    check("billing.email.enabled: true?", j, Review);
    check("billing.email.enabled: false.", r#"{"billing":{"email":{"enabled":"false"}}}"#, Review);
    check("billing.email.enabled: true.", r#"{"billing":{"email":{"enabled":null}}}"#, Review);
    let r = req("billing.email.enabled: true.", &[j, j]);
    assert_eq!(verify(&r).unwrap().content.outcome.decision, Review);
}

#[test]
fn atmosphere_claims_respect_scope_and_missing_flags() {
    let j = r#"{"attributes":{"Ambience":{"casual":true,"trendy":false,"romantic":null}}}"#;
    check("The atmosphere is casual.", j, Pass);
    check("The ambiance is casual and trendy.", j, Fail);
    check("The atmosphere is romantic.", j, Review);
    check("The atmosphere is not trendy.", j, Review);
    check("A non-trendy atmosphere.", j, Review);
    check("A non‑trendy atmosphere.", j, Review);
    check("Customers said it had a trendy atmosphere.", j, Review);
    check("The atmosphere is casual. Staff are helpful.", j, Review);
}

#[test]
fn attribution_is_not_a_business_assertion() {
    let j = r#"{"attributes":{"RestaurantsReservations":false},"review_info":[{"review_text":"We had lunch here. They accept reservations. We paid exactly 23.50."},{"review_text":"I loved the fresh fish."}]}"#;
    check("One reviewer said “I loved the fresh fish.”", j, Pass);
    check("Customers said they accept reservations.", j, Review);
    check("According to reviews, they accept reservations.", j, Review);
    check("Customers said they accept reservations. They accept reservations.", j, Fail);
    check("One reviewer said “They accept reservations.”", j, Review);
    check("One reviewer wrote “We paid exactly 23.”", j, Review);
    check("One reviewer said “We had lunch here. I loved the fresh fish.”", j, Review);
    check("All reviewers said “I loved the fresh fish.”", j, Review);
    check("One reviewer said “I loved the fresh fish.” The food is excellent.", j, Review);
    let r = req(
        "One reviewer wrote “They accept reservations.”",
        &[
            r#"{"attributes":{"RestaurantsReservations":false},"review_info":[{"review_text":"They accept reservations."}]}"#,
        ],
    );
    let record = verify(&r).unwrap().content;
    assert_eq!(record.outcome.decision, Pass);
    assert!(record
        .graph
        .evidence
        .iter()
        .any(|e| e.receipt.notes.contains(&"/review_info/0/review_text".to_string())));
}

#[test]
fn status_punctuation_preserves_the_complete_value_and_adjacent_claims() {
    for label in ["Won't Fix / Obsolete", "Won’t Fix / Obsolete", "Won't Fix", "Done/Archived"] {
        let doc = format!(r#"{{"status":"{label}","created_at":"2021-06-11"}}"#);
        let answer = format!("Status: {label}.");
        check(&answer, &doc, Pass);
        check(&format!("{answer} Created on 2021-06-11."), &doc, Pass);
        check(&format!("{answer} Created on 2021-06-12."), &doc, Fail);
        check(&format!("{answer} Created on 2021-06-11."), &format!(r#"{{"status":"{label}"}}"#), Review);
        check(&format!("{answer} A manager signed off."), &doc, Review);
    }
    check("Status: Won't Fix.", r#"{"status":"Won"}"#, Fail);
    check("Status: Open/Closed.", r#"{"status":"Open"}"#, Review);
    check("Status: Open / Closed.", r#"{"status":"Closed"}"#, Review);
    check("Status: Won't Fix / Obsolete.", r#"{"fields":{"status":{"name":"Won't Fix / Obsolete"}}}"#, Pass);
}
