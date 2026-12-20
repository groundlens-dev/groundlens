// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
// SPDX-License-Identifier: Apache-2.0

use groundlens::{
    gl_core::Source,
    gl_policy::Decision::{self, *},
    policy_lint, policy_resolve, prepare, verify, VerifyRequest,
};
const SERVICE: &str = include_str!("../../../examples/bindings/service.yaml");
const FINANCE: &str = include_str!("../../../examples/bindings/financial.yaml");
const ROUND:&str="id: rounding\nversion: 1.0.0\nextends: groundlens_calculations_v1\ncalculation_rounding: {places: 2, mode: half_up}";
const SOURCE: &str =
    r#"{"created_date":"2023-04-29T09:24:16.000","closed_date":"2023-06-30T11:55:32.000","status":"Closed"}"#;
const DURATION: &str = "The request closed 62 calendar days after it was created.";

fn request(policy: &str, answer: &str, source: &str) -> VerifyRequest {
    let mut r = VerifyRequest::new(
        answer,
        vec![Source { id: "row".into(), text: source.into(), locator: None, provenance: Default::default() }],
    );
    r.policy_yaml = policy.into();
    r.locale = "en".into();
    r
}
fn check(policy: &str, answer: &str, source: &str, want: Decision) {
    let r = request(policy, answer, source);
    let c = verify(&r).unwrap().content;
    assert_eq!(c.input_hash, groundlens::gl_record::input_hash(&prepare(&r)).unwrap());
    assert_eq!(c.outcome.decision, want, "{answer} {source} {:?}", c.graph.evidence);
}
#[test]
fn round_once_with_signed_ties_and_no_float_tolerance() {
    let even = ROUND.replace("half_up", "half_even");
    for (a, b, up, bank) in [
        ("1", "8", "0.13", "0.12"),
        ("-1", "8", "-0.13", "-0.12"),
        ("1", "-8", "-0.13", "-0.12"),
        ("3", "8", "0.38", "0.38"),
        ("1", "3", "0.33", "0.33"),
        ("124999999", "1000000000", "0.12", "0.12"),
    ] {
        let src = format!(r#"{{"operation":"ratio","left":"{a}","right":"{b}"}}"#);
        check(ROUND, up, &src, Pass);
        check(&even, bank, &src, Pass);
        check(ROUND, "0.125", &src, Fail);
    }
    check(ROUND, "1.01", r#"{"operation":"add","left":"1","right":"0.005"}"#, Pass);
    check(ROUND, "1", r#"{"operation":"ratio","left":"1","right":"0"}"#, Review);
    check("groundlens_calculations_v1", "0.33", r#"{"operation":"ratio","left":"1","right":"3"}"#, Review);
}
#[test]
fn field_map_keeps_alias_conflicts_and_calendar_precision() {
    let answer = "Status: Closed. Closing date: 2023-06-30.";
    check(SERVICE, answer, SOURCE, Pass);
    check(SERVICE, answer, &SOURCE.replace("06-30", "06-29"), Fail);
    for s in [
        SOURCE.replace("11:55", "27:55"),
        SOURCE.replace(".000", ".000-05:00"),
        SOURCE.replace("06-30", "06-31"),
        SOURCE.replace("closed_date", "other"),
        SOURCE.replace("{", r#"{"closed_at":"2023-07-01","#),
    ] {
        check(SERVICE, answer, &s, Review);
    }
    let nested="id: nested\nversion: 1\nextends: groundlens_fields_v1\nfield_map:\n  /status: {path: /payload/state}";
    check(nested, "Status: Closed.", r#"{"payload":{"state":"Closed"}}"#, Pass);
    check(nested, "Status: Closed.", r#"{"payload":{"state":"Open"}}"#, Fail);
    check(nested, "Status: Closed.", r#"{"status":"Closed"}"#, Review);
}
#[test]
fn unbound_duration_needs_evidence_and_bound_duration_needs_both_dates() {
    check("groundlens_fields_v1", DURATION, SOURCE, Review);
    check(SERVICE, DURATION, SOURCE, Pass);
    check(SERVICE, &DURATION.replace("62", "61"), SOURCE, Fail);
    check(SERVICE, DURATION, &SOURCE.replace("closed_date", "other"), Review);
    check(SERVICE, DURATION, &SOURCE.replace("06-30", "03-15"), Review);
    let mut r = request(SERVICE, DURATION, SOURCE);
    r.scope.insert("entity".into(), "Acme".into());
    assert_eq!(verify(&r).unwrap().content.outcome.decision, Review);
    r.scope.clear();
    r.sources.push(r.sources[0].clone());
    assert_eq!(verify(&r).unwrap().content.outcome.decision, Review);
}
#[test]
fn policy_selects_operands_and_preserves_original_evidence() {
    let s = r#"{"AssetsCurrent20231231":"60029000000","AssetsCurrent20241231":"58942000000"}"#;
    let a = "Current assets changed by -1.81% from year-end 2023 to year-end 2024, rounded to two decimals.";
    check(FINANCE, a, s, Pass);
    check(FINANCE, &a.replace("-1.81", "-1.80"), s, Fail);
    check(FINANCE, &a.replace("2024", "2025"), s, Review);
    check(FINANCE, &format!("{a} Approved."), s, Review);
    check(FINANCE, a, "{}", Review);
    let c = verify(&request(FINANCE, a, s)).unwrap().content;
    assert_eq!(c.graph.evidence[0].receipt.notes, ["/AssetsCurrent20231231", "/AssetsCurrent20241231"]);
    assert!(c.graph.evidence[0].rationale.contains("HalfUp"));
}
#[test]
fn validate_and_round_trip_bindings() {
    for s in [SERVICE, FINANCE, ROUND] {
        let x = policy_lint(s).unwrap();
        assert!(x.1.is_empty());
        assert_eq!(policy_lint(&policy_resolve(s).unwrap()).unwrap(), x);
    }
    assert_ne!(policy_lint(ROUND).unwrap().0, policy_lint(&ROUND.replace("half_up", "half_even")).unwrap().0);
    for bad in [
        ROUND.replace("places: 2", "places: 10"),
        SERVICE.replace("/closed_date", "bad"),
        FINANCE.replace("{value}", "{invalid}"),
        SERVICE.replace("calendar_days", "guess"),
        SERVICE.replace("/closed_date", "/created_date"),
        SERVICE.replace("/closed_at", "/unknown"),
    ] {
        assert!(!policy_lint(&bad).unwrap().1.is_empty(), "{bad}");
    }
}

#[test]
fn ambiguous_paths_and_duplicate_records_cannot_prove_an_answer() {
    check(
        SERVICE,
        "Closed on 2023-06-30.",
        r#"{"closed_date":"2022-01-01","closed_date":"2023-06-30"}"#,
        Review,
    );
    check(
        SERVICE,
        DURATION,
        r#"{"created_date":"2023-04-29","closed_date":"2022-01-01","closed_date":"2023-06-30"}"#,
        Review,
    );
    check(SERVICE, &format!("{DURATION} Payment approved."), SOURCE, Review);
    let ambiguous = SERVICE.replace(
        "decision:",
        r#"  - template: "The request closed {value} after it was created."
    operation: calendar_days
    left: /created_date
    right: /closed_date
decision:"#,
    );
    check(&ambiguous, DURATION, SOURCE, Review);
}

#[test]
fn unknown_date_role_is_not_three_independent_amounts() {
    check(
        SERVICE,
        "The closure took place on 2023-11-14.",
        r#"{"created_date":"2023-11-01","status":"Closed"}"#,
        Review,
    );
    check(SERVICE, "Status: Open. Unspecified date 2023-11-14.", SOURCE, Fail);
    check(SERVICE, "Closed on 2023-11-14.", SOURCE, Fail);
}

const SCOPED: &str = include_str!("../../../examples/bindings/scoped.yaml");
const ROW: &str = r#"{"issuer":{"cik":"50863"},"balance_date":"2023-12-30","currency":"USD","current_assets":43269000000,"current_liabilities":28053000000}"#;
const CLAIM: &str = "At year-end 2023, working capital stood at 15,216,000,000 USD.";

#[test]
fn check_all_context_before_accepting_arithmetic() {
    check(SCOPED, CLAIM, ROW, Pass);
    check(SCOPED, "Working capital at December 30, 2023 was 15216000000 USD.", ROW, Pass);
    check(SCOPED, &CLAIM.replace("216", "217"), ROW, Fail);
    for (from, to, path) in [
        ("50863", "12345", "/issuer/cik"),
        ("2023-12-30", "2023-12-31", "/balance_date"),
        ("USD", "EUR", "/currency"),
        ("currency", "missing", "/currency"),
        ("\"50863\"", "50863", "/issuer/cik"),
    ] {
        let r = request(SCOPED, CLAIM, &ROW.replace(from, to));
        let result = verify(&r).unwrap().content;
        assert_eq!(result.outcome.decision, Review);
        assert!(result.graph.evidence[0].rationale.contains(path));
    }
    check(SCOPED, &format!("{CLAIM} Paid."), ROW, Review);
    check(SCOPED, &CLAIM.replace("stood at", "exceeded"), ROW, Review);
    check(SCOPED, &CLAIM.replace("USD", "EUR"), ROW, Review);
}
#[test]
fn locale_is_declared_and_grouping_is_strict() {
    let source = ROW.replace("43269000000", "\"28052998765.5\"");
    for (fmt, amount) in [("en_us", "-1,234.50"), ("de_de", "-1.234,50"), ("fr_fr", "-1\u{202f}234,50")] {
        check(&SCOPED.replace("en_us", fmt), &CLAIM.replace("15,216,000,000", amount), &source, Pass);
    }
    for bad in [
        "15,216,00,000",
        "15.216.000.000",
        "15,216,000,000.0,0",
        "15,,216,000,000",
        "015,216,000,000",
        "15,216,000,000.",
        "1e5",
        "--1",
        "15,216,000,000 USD",
    ] {
        check(SCOPED, &CLAIM.replace("15,216,000,000", bad), ROW, Review);
    }
    check(&SCOPED.replace("    answer_format: en_us\n", ""), CLAIM, ROW, Review);
}
#[test]
fn lint_context_and_aliases() {
    for bad in [
        SCOPED.replace("/currency", "currency"),
        SCOPED.replace("/currency", "/current_assets"),
        SCOPED.replace("USD\"\n    answer_format", "\"\n    answer_format"),
        SCOPED.replace(
            "At year-end 2023, working capital stood at {value}",
            "Working capital at December 30, 2023 was {value}",
        ),
        SCOPED.replace("stood at {value}", "stood still"),
    ] {
        assert!(!policy_lint(&bad).unwrap().1.is_empty(), "{bad}");
    }
}

#[test]
fn overlapping_aliases_cannot_silently_change_the_value() {
    let policy = SCOPED.replace(
        "    context:",
        "      - \"At year-end 2023, working capital stood at 1{value} USD.\"\n    context:",
    );
    check(&policy, CLAIM, ROW, Review);
}

const RECON: &str = include_str!("../../../examples/bindings/reconciliation.yaml");
const INCOME: &str = r#"{"issuer":"Example","year":"2025","currency":"USD","revenue":1200,"cost":500,"sales":{"external":1100,"related":100},"expenses":{"direct":400,"amortization":100}}"#;
const PROFIT: &str = "Gross profit amounted to 700 USD.";

#[test]
fn reconcile_totals_before_judging_the_claim() {
    check(RECON, PROFIT, INCOME, Pass);
    check(RECON, "Gross profit: 701 USD.", INCOME, Fail);
    let signed = INCOME.replace("1100", "1300").replace("related\":100", "related\":-100");
    check(RECON, PROFIT, &signed, Pass);
    let partial = INCOME.replace("1200", "100");
    for answer in ["Gross profit was -400 USD.", PROFIT] {
        let c = verify(&request(RECON, answer, &partial)).unwrap().content;
        assert_eq!(c.outcome.decision, Review);
        assert!(c.graph.evidence[0].rationale.contains("/sales/related"));
    }
    for bad in [
        INCOME.replace("amortization", "other"),
        INCOME.replace("400", "401"),
        INCOME.replace("1100", "null"),
        INCOME.replace("1100", "1100.1"),
        INCOME.replace("1100", "true"),
        INCOME.replace("1100", "1100, \"external\":1100"),
        INCOME.replace("500", "null"),
    ] {
        check(RECON, PROFIT, &bad, Review);
    }
    let cents = INCOME.replace("1100", "\"1099.995\"").replace("related\":100", "related\":\"100.005\"");
    check(RECON, PROFIT, &cents, Pass);
    check(RECON, PROFIT, &cents.replace("100.005", "100.004"), Review);
}
#[test]
fn financial_grammar_preserves_metric_units_period_and_scope() {
    for s in [
        "The company reported gross profit of 700 USD.",
        "Gross profit was not 700 USD.",
        "Gross profit totaled 700 EUR.",
        "Net profit totaled 700 USD.",
        "Gross profit totaled 700 USD. Approved.",
        "Gross profit totaled about 700 USD.",
    ] {
        check(RECON, s, INCOME, Review);
    }
    let policy = FINANCE
        .replace("Working capital at December 31, 2024 was", "At year-end 2024, working capital stood at")
        .replace("    operation:", "    financial_grammar: true\n    operation:");
    let src = r#"{"AssetsCurrent20241231":120,"LiabilitiesCurrent20241231":70,"AssetsCurrent20231231":100}"#;
    for s in [
        "Working capital totaled 50 USD at the end of 2024.",
        "Between year-end 2023 and year-end 2024, the change in current assets was 20 USD.",
        "Year-over-year growth in current assets for 2024 was 20% (rounded to two decimal places).",
    ] {
        check(&policy, s, src, Pass);
        check(&policy, &s.replace("2024", "2025"), src, Review);
    }
    check(&policy, "Working capital was 55 USD at year-end 2024.", src, Fail);
    check(
        &policy,
        "From year-end 2024 to year-end 2023, the change in current assets was 20 USD.",
        src,
        Review,
    );
    check(&policy, "Year-over-year growth in current assets for 2024 was 20%.", src, Review);
    check(&policy, "Working capital was 50 USD at December 31, 2024.", src, Review);
    check(
        &policy.replace("financial_grammar: true", "financial_grammar: false"),
        "Working capital totaled 50 USD at the end of 2024.",
        src,
        Review,
    );
}
#[test]
fn lint_reconciliation_and_grammar() {
    for bad in [
        RECON.replace("/sales/related", "/sales/external"),
        RECON.replace("/sales/related", "/expenses/direct"),
        RECON.replace("/sales/related", "/cost"),
        RECON.replace("/sales/related", "/issuer"),
        RECON.replace("/sales/related", "not-a-pointer"),
        RECON.replace("/cost: [", "/other: ["),
        RECON.replace("[/sales/external, /sales/related]", "[]"),
        RECON.replace("Gross profit", "Net income"),
        RECON.replace("subtract", "add"),
        RECON.replace("    operation:", "    aliases: ['Gross profit totaled {value} USD.']\n    operation:"),
    ] {
        assert!(!policy_lint(&bad).unwrap().1.is_empty(), "{bad}");
    }
}
