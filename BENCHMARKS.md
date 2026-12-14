# GroundLens 7.0.0 benchmarks

The field policy caught contradictions at known JSON paths. On long business
descriptions it deferred most answers and approved none. For free text, more
annotated errors passed than in 6.0.5. Evaluate these trade-offs separately.

## RAGTruth · 2,700 test answers

We replayed all test answers against the supplied sources, including refusals
and the truncated answer. Each task contributes 900 answers. An annotation
means the answer contains at least one labelled span. It does not tell us
whether the verifier located that span. An unannotated answer can still be wrong.
These results describe a development replay. We inspected examples during development.

| Engine and policy | Annotated PASS | Annotated REVIEW | Annotated FAIL | Unannotated PASS | Unannotated REVIEW | Unannotated FAIL |
|---|---:|---:|---:|---:|---:|---:|
| 6.0.5 default, archived | 728 | 31 | 184 | 1,474 | 33 | 250 |
| 7.0.0 default | 762 | 30 | 151 | 1,555 | 28 | 174 |
| 7.0.0 fields 1.4.0 | 287 | 422 | 234 | 1,296 | 330 | 131 |

The default allowed 34 more annotated answers through and rejected 76 fewer
unannotated answers. Changes to numeric extraction can remove a spurious
failure while leaving another error undetected. A summary word limit, for
example, tells us nothing about the factual accuracy of the summary.

| Task | Annotated PASS, 6.0.5 | Annotated PASS, 7.0 fields | All PASS | All REVIEW | All FAIL |
|---|---:|---:|---:|---:|---:|
| QA | 121 | 125 | 842 | 22 | 36 |
| Summary | 151 | 162 | 741 | 27 | 132 |
| Data2txt | 456 | 0 | 0 | 703 | 197 |

The last three columns use the 7.0 field policy. Only Data2txt supplied JSON
records. Plain passages trigger no field coverage check. The zero in Data2txt
reflects **zero approvals**. REVIEW alone establishes no error.

### What the checker can point to

Of the 197 Data2txt failures, 156 had an explicit structured or datetime
contradiction. Of those, 154 answers had an annotation somewhere and two did
not. In 148 of 156 answers a uniquely matched fragment overlapped a human annotation. Overlap alone cannot validate a specific explanation.
A narrower offline routing example held those 156 answers for correction and
escalated 744, including numeric failures without a field contradiction.

In a pre-existing subset of 450 answers with archived Jev decisions, 150 were
Data2txt. The 36 field contradictions in that subset received 32 FAIL and four
REVIEW from Jev. No fresh model calls were made. This comparison cannot establish
a production cost saving or superiority over a semantic judge.

## Public Jira records · controlled probes

We paired real fields from [The Public Jira Dataset](https://doi.org/10.5281/zenodo.15719919)
with template-generated assertions and expected decisions. These test field
binding under controlled changes. They do not measure naturally generated answers.

| Probe set | Answers | Correct PASS | Correct FAIL | Expected REVIEW returned | Extra REVIEW | Wrong automatic decisions |
|---|---:|---:|---:|---:|---:|---:|
| Compound reserve | 1,000 | 363 | 378 | 200 | 59 | 0 |
| Separate ticket set | 500 | 150 | 150 | 100 | 100 | 0 |

On the reserve set, 37 supported and 22 contradicted answers went to review.
Templates constrain the language substantially. The probe files and archived
provider decisions are separate research inputs and are not bundled here.

## Reproduce the public field-policy run

Use Python 3.10+ and Rust from this checkout. Place the two files from
[RAGTruth](https://github.com/ParticleMedia/RAGTruth/tree/main/dataset)
in an otherwise empty directory. The script selects the test split and uses
the original question for QA. It serializes business records as JSON.

```sh
cargo build --release --locked -p groundlens --example replay_fields
python3 scripts/replay_fields.py /path/to/data fields.csv --binary target/release/examples/replay_fields
```

SHA-256 of the inputs used here

- `response.jsonl` — `e4c2e4ac24fff676d8984cc61c35d791612fadc58015335d97dd632375e18073`
- `source_info.jsonl` — `0dffc26ea9f3c1c3d7c7e8336b56ef1646e3cec876edffcca3c9c624d12d578b`

See [field formats and limitations](docs/design/field-verifiers.md) and
[the original six-dataset report](BENCHMARK.md) for the 6.0.5 baseline.
