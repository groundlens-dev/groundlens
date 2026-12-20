# Checking structured records

## Upgrading from 6.x

Follow the [installation guide](../getting-started/installation.md). Keep your existing policy for numeric workflows.
Select `policy="groundlens_fields_v1"` in Python or set Rust
`VerifyRequest.policy_yaml` to `"groundlens_fields_v1"`. The policy is embedded
in both distributions. No model or extra dependencies are needed.

Replay representative traffic before rollout. Even with the default policy,
numeric boundaries and summary headers can change decisions. Old signatures
remain verifiable. New records include the new engine version in their hashes.
Rust callers that depend on the length of the public `BUILTIN` array must
allow four entries in 7.1.0. Prefer lookup by name.

Use this policy for named dates and opening hours. For a difference between two dates or times, use the separate [calculation policy](../guides/calculations.md).

## Field policy 1.4.0

Both decision lists (any_contradiction_from and unsupported_from) must explicitly name the channel. The check runs when a source looks like a JSON object. Provide one well-formed record per source with unique keys. Use scope and matching provenance to select a single entity. Multiple unrelated tickets or invoices should be verified separately. Plain text does not activate field coverage. A default PASS must never be treated as a field-coverage receipt.

- **Binding.** The checker follows named paths. It checks ticket keys, status, priority, payment status, membership in fixVersions, company, invoice total and currency, user quotations, ratings and selected business attributes. It accepts known Jira fields below /fields, including status and priority names and version objects. A related issue is distinct from the ticket key. An empty version list can refute a membership claim. A missing list cannot.
- **Dates and hours.** Named ISO calendar days and UTC timestamps are supported for source dates. Convert non-UTC timestamps upstream using an explicit time-zone rule. Weekly opening hours use English weekday names and one interval per day. Equal endpoints are ambiguous. A missing day cannot prove a daily schedule.
- **Coverage.** A supported field covers its matched answer span. Text outside those spans becomes unsupported evidence with the note unverified_text, except for punctuation and limited grammatical glue. Look up the evidence claim_id in the prepared claims for normalized byte offsets. Missing or conflicting fields and gaps request REVIEW. An explicit contradiction still takes precedence under this policy.
- **Normalization.** Labels, selected English and Spanish expressions, nested objects and version arrays are supported. Recognized literal quotes and message substrings check user_message without interpreting their contents as assertions. A quotation can verify what a customer said. It cannot verify that a task was completed. For invoices provide integer amounts or exact decimal strings and a currency code.

For example, given `{"invoice":{"company":"Acme","total":"120.00","currency":"EUR"}}`, “The invoice total is 120 EUR” is supported. Adding “and payment has been authorized” leaves that clause uncovered. Replacing the currency with USD contradicts /invoice/currency. Each receipt names the logical field and, when different, its actual source pointer.

### Individual assertions and whole-answer routing

The structured extractor recognizes coordinated labels such as “Status: Open and priority: High” and “Estado: Open y prioridad: High”. It checks both against the same scoped record. A recognized second predicate ends the preceding enum value. A conjunction inside a name such as “Research and Development” stays in the value. Guards still see the surrounding sentence. Reported user messages retain their quotation checks.

Unverified text is split at sentence and selected clause boundaries for attribution. Each remaining claim keeps a byte range in the normalized answer. For example, “Status: Open and payment has been authorized” can support the status while leaving payment unresolved. Splitting never turns a gap into support. Quoted passages and unfamiliar constructions can remain grouped. This grammar does not resolve pronouns or infer omitted subjects.

Run the offline example from the workspace root with one JSON request per line.

```sh
cargo run --locked -p groundlens --example field_route <<'JSON'
{"answer":"Status: Open and priority: High.","sources":[{"id":"ticket","text":"{\"status\":\"Open\",\"priority\":\"High\"}","provenance":{}}]}
JSON
```

The example selects this field policy and emits one plan per answer. A FAIL with an explicit field contradiction is rejected locally. A PASS requires positive field evidence with no outstanding field claims. Everything else is escalated once with all unresolved spans. Keep the original question, sources and answer together for the judge. The example makes no network requests. Projected savings assume one baseline request per answer and count neither retries nor token usage. Validate both false approvals and false rejections before enabling automatic decisions.

### Business descriptions

Use one scoped JSON object for the business. The English patterns check selected descriptions against top-level name, address, city, state, categories and business_stars. Name and street variations require review when they do not match literally. For US state names, the spelling California is normalized to CA. Otherwise use two-letter codes. A verified city does not establish a downtown location.

Categories can be a comma-separated string or an array of strings. Only complete entries count. Absence from the list leaves an assertion unresolved. Structured service checks read boolean attributes such as RestaurantsReservations and OutdoorSeating and individual flags under BusinessParking. WiFi availability accepts either paid or free service. Claims of free WiFi require the free value. A missing or null field cannot contradict a claim.

For example, “They offer outdoor seating, WiFi and street parking” yields distinct receipts. “They do not accept reservations” can be supported by an explicit false flag. A time qualification such as “on Sundays” still needs review. Keep reviews and subjective statements separate from business facts. Quoted opinions are not independent evidence of a service.

These checks require structured sources. They do not perform semantic inference over arbitrary prose. A receipt for one fact is insufficient to approve a full description.

### Nested booleans, attribution and coverage

An explicit assertion such as `account.options.enabled: true` reads only `/account/options/enabled` in a single scoped record. Dotted names use identifier-like object keys and preserve case. A null, missing key or string such as "true" needs review. Natural language requires a schema mapping. For example, “The atmosphere is casual and trendy” checks both corresponding flags under `/attributes/Ambience`. These describe the source's classification, not a universal judgment about the business. Negation and reported opinions are outside this positive pattern.

For a singular attribution such as “One reviewer wrote …”, the engine checks the quoted words against a single `review_info[i].review_text` and records its pointer. A match requires the entire normalized review or an exact sentence excerpt of at least four words delimited by terminal punctuation and whitespace. The sentence boundary rule is heuristic. The result supports the attribution only. The handler never combines different reviews to construct a quote. Unmatched quotes, plural claims and recognized paraphrases remain unresolved. It does not infer general agreement from a single match.

The offline field_route example reports coverage over distinct field and gap spans in the normalized answer. A span counts as supported only if all structured and datetime checks sharing its exact offsets are supported. The ratio is null without spans. This is diagnostic information, not a probability or a measure of semantic completeness. A single unresolved span still blocks local acceptance. The independent policy decision must also be PASS. The example makes at most one escalation plan per answer.

### Limits

This is bounded pattern matching. An unsupported phrasing, a qualified assertion or a long narrative can create extra reviews. A review is not a detected factual error. Standard numeric evidence can still affect verdicts for numbers outside recognized fields. The policy assumes trusted schemas and unambiguous entity scope. Do not infer semantic completeness from the absence of gaps.

### Evaluation protocol

The measure example accepts one VerifyRequest JSON per line and emits a decision, engine microseconds and evidence. Use a release build, discard warm-up calls and report results separately per source format. Separate held-out issue IDs from development probes. Count projected avoided calls separately for explicit contradictions and fully covered answers. Check wrong-field distractors and the extra review burden before changing routing.

## Historical RAGTruth replay with field policy 1.0.0

These figures predate the coverage check.


The archive contains 2,700 answers for 450 sources, including 900 structured descriptions. The original build reproduced every stored input hash and decision. The Jev subset contains 450 answers, one per source. Rules were developed with access to this corpus. These are exploratory measurements. No independent holdout was used.

| Configuration | Annotated answers given PASS | Unannotated answers given FAIL | REVIEW |
| --- | ---: | ---: | ---: |
| Original | 728 | 250 | 64 |
| Parsing changes only | 753 | 218 | 62 |
| Parsing changes and field policy | 588 | 175 | 269 |

Parsing changes affect the default path. They cover tight numeric ranges, a narrow summary header pattern, COVID-19 and Unicode-safe scale matching. Investigate the 25 net additional annotated passes before shipping those changes. The field policy reverses 161 original annotated passes but also introduces 21 new ones. A PASS still leaves unrelated assertions unchecked.

## Historical routing simulation

Only hold an answer for correction when an explicit field contradiction exists. Forward everything else to Jev, including local passes. This rule is evaluated offline and is separate from the policy decision.

| Population | Held | With any annotation | Unique fragment overlapping an annotation |
| --- | ---: | ---: | ---: |
| Full replay | 108 / 2700 | 106 | 101 |
| Archived Jev subset | 26 / 450 | 25 | 23 |

All holds were in Data2txt (108/900, 26/150 respectively). Of 108, 65 previously passed, 42 already failed and one was under review. The two unannotated holds are 10363 and 9214. The overlap measure counts an answer once if any unique matched fragment intersects an annotation. It does not validate every reason. The archived Jev decisions on the 26 holds were 22 FAIL and four REVIEW. A hold requires a correction path. Avoiding 26 requests assumes one call per answer and excludes retries. No calendar-date claims were tested by this replay.

## Reproduce

Use the two public RAGTruth files `source_info.jsonl` and `response.jsonl`. Compare a new run with the historical [7.0 results](https://github.com/groundlens-dev/groundlens/blob/main/BENCHMARKS.md). An optional original `pilot.zip` adds historical decisions. Run from the repository root with Python 3.10+ and Rust.

```sh
cargo test --locked --workspace
cargo build --locked -p groundlens --example replay_fields
python3 scripts/replay_fields.py /path/to/data fields-results.csv
```
