// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

use groundlens::{
    gl_core::Source,
    gl_policy::Decision::{self, *},
    prepare, verify, VerifyRequest,
};
fn request(answer: &str, src: &str) -> VerifyRequest {
    let mut r = VerifyRequest::new(
        answer,
        vec![Source { id: "ledger".into(), text: src.into(), locator: None, provenance: Default::default() }],
    );
    r.policy_yaml = "groundlens_calculations_v1".into();
    r
}
fn expect(r: VerifyRequest, want: Decision) {
    let result = verify(&r).unwrap().content;
    assert_eq!(result.input_hash, groundlens::gl_record::input_hash(&prepare(&r)).unwrap());
    assert_eq!(result.outcome.decision, want, "{r:?} {:?}", result.graph.evidence);
    assert_eq!(result.graph.evidence.len(), 1);
    let e = &result.graph.evidence[0];
    assert_eq!(e.verifier_id, "groundlens.arithmetic");
    if want != Review {
        assert_eq!(e.receipt.source_id.as_deref(), Some("ledger"));
    }
}
fn check(op: &str, a: &str, b: &str, answer: &str, want: Decision) {
    let s = format!(r#"{{"operation":"{op}","left":"{a}","right":"{b}"}}"#);
    expect(request(answer, &s), want);
}
#[test]
fn single_result_bound_to_an_operation() {
    for (op, a, b, answer) in [
        ("subtract", "5829", "5735", "94"),
        ("add", "0.1", "0.2", "0.3"),
        ("ratio", "-4", "8", "-0.50"),
        ("percent_change", "80", "100", "25%"),
        ("margin", "100", "65", "35"),
        ("discount", "200", "180", "10%"),
        ("subtract", "0", "0", "0"),
        ("add", "0.000000001", "-1", "-0.999999999"),
    ] {
        check(op, a, b, answer, Pass);
        check(op, a, b, "88", Fail);
        check(op, a, b, &format!("{answer} and payment approved"), Review);
    }
    check("subtract", "5829", "5735", "5829", Fail);
    check("subtract", "5735", "5829", "94", Fail);
}
#[test]
fn elapsed_time() {
    for (op, a, b, v) in [
        ("months", "2026-03", "2026-12", "9 meses"),
        ("months", "2025-11", "2026-02", "3 months"),
        ("days", "2024-02-28", "2024-03-01", "2"),
        ("days", "1900-02-28", "1900-03-01", "1"),
        ("days", "1999-12-31", "2001-01-01", "367 días"),
        ("hours", "10:30", "22:30", "12 hours"),
        ("minutes", "2024-02-29T23:45Z", "2024-03-01T00:15Z", "30 minutos"),
        ("hours", "2025-12-31T23:00Z", "2026-01-01T01:00Z", "2"),
    ] {
        check(op, a, b, v, Pass);
        check(op, a, b, "8", Fail);
    }
    for (text, q) in [
        ("Estamos en diciembre. En marzo sucedió tal cosa.", "¿Cuánto hace que sucedió tal cosa?"),
        ("It is December. It happened in March.", "How many months ago did it happen?"),
    ] {
        for (v, want) in [("8", Fail), ("9", Pass), ("10", Fail), ("9 days", Review)] {
            let mut r = request(v, text);
            r.question = Some(q.into());
            expect(r, want);
        }
    }
}
#[test]
fn no_guessing() {
    for (op, a, b) in [
        ("ratio", "12", "0"),
        ("ratio", "1", "3"),
        ("percent_change", "0", "1"),
        ("add", "1e10", "1"),
        ("add", "1,50", "2"),
        ("add", "1.0000000001", "2"),
        ("add", "9999999999999999999", "2"),
        ("percent_change", "999999999999999999", "-999999999999999999"),
        ("months", "2024-13", "2025-03"),
        ("months", "2024-03-15", "2024-12-14"),
        ("months", "december", "march"),
        ("months", "2024-10", "march"),
        ("days", "2023-02-29", "2023-03-01"),
        ("days", "2023-02-24", "2023-02-23"),
        ("minutes", "23:40", "00:10"),
        ("hours", "03:15", "05:30"),
        ("minutes", "24:00", "24:05"),
        ("hours", "2025-01-01T12:00Z", "2025-01-01T13:00"),
        ("hours", "23:00", "23:59"),
        ("unknown", "1", "2"),
    ] {
        check(op, a, b, "3", Review)
    }
    for text in [
        "",
        "It is December. It happened in March or May.",
        r#"{"operation":"add","left":"1","left":"2","right":"2"}"#,
        r#"{"operation":"add","left":"1","right":"2","currency":"EUR"}"#,
    ] {
        expect(request("3", text), Review);
    }
    let mut r = request("3", r#"{"operation":"add","left":"1","right":"2"}"#);
    r.question = Some("subtract".into());
    expect(r.clone(), Review);
    r.question = None;
    r.scope.insert("entity".into(), "B".into());
    expect(r.clone(), Review);
    r.scope.clear();
    r.sources.push(Source { id: "other".into(), ..r.sources[0].clone() });
    expect(r, Review);
}
#[test]
fn opt_in_only() {
    let mut r = request("94", r#"{"operation":"subtract","left":"5829","right":"5735"}"#);
    for p in ["groundlens_default_v1", "groundlens_fields_v1"] {
        r.policy_yaml = p.into();
        let result = verify(&r).unwrap().content;
        assert!(result.graph.evidence.iter().all(|e| e.verifier_id != "groundlens.arithmetic"));
    }
}
