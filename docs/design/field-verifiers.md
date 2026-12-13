# Deterministic field checks before Jev

Experimental branch based on f119aa5. Both checks live in groundlens-verifiers. No new packages, credentials or model calls are required.

## Contract

Use policies/groundlens_fields_v1.yaml as VerifyRequest.policy_yaml (file contents). A channel runs when both any_contradiction_from and unsupported_from explicitly name it and at least one source looks like a JSON object. The original shipped policies remain unchanged. Supply one well-formed JSON object per source, with unique keys, for a single entity. For multiple entities set the request scope and matching source provenance. Identity is supplied by the caller. The checks do not infer which company a sentence is about.

- groundlens.datetime accepts named ISO calendar dates for created_at, updated_at, resolved_at, closed_at and due_date. Map timestamps to dates upstream with a declared time zone. Invalid or ambiguous recognized dates go to REVIEW. Weekly hours use English weekday names and one opening interval per day, including overnight ranges. Equal endpoints are ambiguous. A missing day cannot prove a daily schedule.
- groundlens.structured checks explicit status, priority and payment_status assignments, business_stars and selected English statements about WiFi, OutdoorSeating, RestaurantsReservations and RestaurantsTakeOut in attributes.
- Each recognized field has an answer byte span, a JSON pointer and a rationale. A unique source value yields a source ID. Conflicting values, missing fields and unsupported formats within recognized patterns require review. Unrecognized phrases can still pass. Free text, negation, multiple daily shifts and timezone arithmetic need further work.

Example source: `{"created_at":"2024-02-29","resolved_at":"2024-03-01","status":"Closed"}`. For “Resolved on 2024-02-29” the contradiction points to /resolved_at. A match in /created_at cannot clear it.

## RAGTruth replay

The archive contains 2,700 answers for 450 sources, including 900 structured descriptions. The original build reproduced every stored input hash and decision. The Jev subset contains 450 answers, one per source. Rules were developed with access to this corpus. These are exploratory measurements. No independent holdout was used.

| Configuration | Annotated answers given PASS | Unannotated answers given FAIL | REVIEW |
| --- | ---: | ---: | ---: |
| Original | 728 | 250 | 64 |
| Parsing changes only | 753 | 218 | 62 |
| Parsing changes and field policy | 588 | 175 | 269 |

Parsing changes affect the default path. They cover tight numeric ranges, a narrow summary header pattern, COVID-19 and Unicode-safe scale matching. Investigate the 25 net additional annotated passes before shipping those changes. The field policy reverses 161 original annotated passes but also introduces 21 new ones. A PASS still leaves unrelated assertions unchecked.

## Candidate routing rule

Only hold an answer for correction when an explicit field contradiction exists. Forward everything else to Jev, including local passes. This rule is evaluated offline and is separate from the policy decision.

| Population | Held | With any annotation | Unique fragment overlapping an annotation |
| --- | ---: | ---: | ---: |
| Full replay | 108 / 2700 | 106 | 101 |
| Archived Jev subset | 26 / 450 | 25 | 23 |

All holds were in Data2txt (108/900, 26/150 respectively). Of 108, 65 previously passed, 42 already failed and one was under review. The two unannotated holds are 10363 and 9214. The overlap measure counts an answer once if any unique matched fragment intersects an annotation. It does not validate every reason. The archived Jev decisions on the 26 holds were 22 FAIL and four REVIEW. A hold requires a correction path. Avoiding 26 requests assumes one call per answer and excludes retries. No calendar-date claims were tested by this replay.

## Reproduce

Use the original pilot.zip with local.json, jev.json and manifest.json alongside source_info.jsonl and response.jsonl. Run from the repository root with Python 3.10+ and Rust.

```sh
cargo test --locked --workspace
cargo build --locked -p groundlens --example replay_fields
python3 scripts/replay_fields.py /path/to/data fields-results.csv
```

For the next evaluation, split Jira by project and issue before writing templates. Compare the correct date with a different event date from the same issue, then remove the field and introduce a conflicting record. Retain the issue ID, event role, original timestamp and timezone rule. Use MASSIVE English and Spanish to test time expressions with independently grounded records. Use Banking77 and CLINC150 as intent-only controls. An intent label alone cannot establish that an event occurred.
