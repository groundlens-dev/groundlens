# GroundLens benchmarks

- [7.1.0 controlled verification](#controlled-checks-on-structured-data) covers SEC, Public Jira, NYC 311 and FinQA.
- [7.1.0 natural-language answers](#natural-language-answers-from-ragtruth) covers the full RAGTruth corpus.
- [7.1.0 policy bindings](#710-policy-bindings) covers controlled NYC 311 and SEC statements.
- [7.0.0 field verification](#700-field-verification) covers RAGTruth and controlled Jira probes.
- [6.0.5 baseline](#605-baseline) reports results on six datasets, including FinQA and LLM-AggreFact.

## Controlled checks on structured data

| Dataset | Checks | Correct automatic decisions | Incorrect automatic decisions | Sent to review | Median latency |
|---|---:|---:|---:|---:|---:|
| SEC | 1,000,000 | 382,260 | 0 | 617,740 | 0.164 ms |
| Public Jira | 200,000 | 128,000 | 0 | 72,000 | 0.170 ms |
| NYC 311 | 200,000 | 128,000 | 0 | 72,000 | 0.259 ms |
| FinQA | 1,344 | 1,344 | 0 | 0 | 0.102 ms |

> **Sources and sampling.** [SEC](https://www.sec.gov/data-research/sec-markets-data/financial-statement-data-sets) uses ten variants of each of 100,000 calculations from 79,241 annual 10-K and quarterly 10-Q filings in the U.S. Securities and Exchange Commission’s financial statement datasets.
> [Public Jira](https://doi.org/10.5281/zenodo.15719919) uses one claim per issue from 50,000 tickets each in the Apache, Jira, Mojang and Red Hat collections of *The Public Jira Dataset*.
> [NYC 311](https://data.cityofnewyork.us/d/erm2-nwe9) uses one claim per closed service request from New York City’s open data portal, sampled in January and July of 2021–2025.
> [FinQA](https://github.com/czyssrs/FinQA) uses four candidate answers per question for 336 single-step financial report questions from the development and test splits, with the operation and operands supplied.

These checks use controlled claims and reference decisions. Only PASS and FAIL count as automatic decisions. REVIEW includes missing evidence and unsupported wording. The results describe these test cases and do not estimate accuracy on unrestricted model output.

### How to interpret the 7.1.0 results

These are development and regression tests. Each row uses a task-specific policy.
Latency is the median time per local Rust verification after warm-up, excluding
data preparation and transport. Runs used the release build on macOS ARM64.
No model was called. Timings reflect the workload and machine load during each run.

- **SEC.** The financial calculation run used 21 quarterly archives from 2019–2026
  and 7,554 issuers. It predates the status punctuation fix. Each calculation
  has six candidate answers across three wording styles and four controls.
  Of the reviews, 426,610 were required by the test conditions and 191,130
  had computable answers outside the accepted wording. The separate comparison
  with figures reported in filings is outside this table.
- **Public Jira and NYC 311.** Each sample contains 200,000 distinct records
  with 80,000 supported statements, 80,000 contradictions and 40,000 incomplete
  inputs. Both returned 64,000 PASS and 64,000 FAIL. In each sample all 40,000
  incomplete inputs went to review, as did 32,000 otherwise decidable paraphrases.
  The identical counts reflect the common test design. Both runs reproduced
  every decision on a second pass.
- **Jira selection.** We sampled from an initial segment of the anonymized archive
  after excluding earlier pilot keys. The field policy checked identifiers,
  status, update dates and compound claims. Twelve false rejections in the
  original run involved the status `Won't Fix / Obsolete`. Preserving punctuation
  restored nine supported claims to PASS and three incomplete claims to REVIEW.
- **NYC selection.** We sampled 20,000 requests per month from the first 50,000
  closed requests ordered by ID for each selected month, excluding pilot IDs
  and negative intervals. The [service policy](examples/bindings/service.yaml)
  checked creation and closure dates, status and elapsed calendar days across
  17 agencies. The punctuation fix changed no NYC decisions.
- **FinQA.** The calculation policy checked 183 test and 153 development questions
  with a reference addition or subtraction. Each contributed the correct result
  and three distractors. Retrieval and formula selection were supplied upstream.

## Natural-language answers from RAGTruth

| Task | Answers | Automatic matches | Automatic mismatches | Sent to review | Median latency |
|---|---:|---:|---:|---:|---:|
| Question answering | 5,934 | 4,243 | 1,472 | 219 | 0.604 ms |
| Summarization | 5,658 | 3,710 | 1,788 | 160 | 0.677 ms |
| Data-to-text | 6,198 | 1,368 | 173 | 4,657 | 1.470 ms |

> **Source and interpretation.** [RAGTruth](https://github.com/ParticleMedia/RAGTruth/tree/main/dataset) contains 17,790 original answers from six models across 2,965 sources. This replay covers all 2,700 test and 15,090 training answers. A match means PASS without an annotated hallucination or FAIL with at least one annotated span. REVIEW is separate. A matching verdict alone cannot show whether GroundLens found the annotated passage.

The field policy approved 9,962 answers, including 2,611 with annotated hallucinations. For data-to-text it approved none. These results measure agreement with human annotations on free text and should be read separately from the controlled checks above.

### RAGTruth by split

| Split | Answers | Automatic matches | Automatic mismatches | Sent to review | Agreement on automatic decisions |
|---|---:|---:|---:|---:|---:|
| Official test | 2,700 | 1,530 | 418 | 752 | 78.54% |
| Training | 15,090 | 7,791 | 3,015 | 4,284 | 72.1% |

These rows regroup the same answers by split. The official test split is the
comparison point for other evaluations. The full corpus is a development
replay, including refusals and truncated outputs. Earlier development also
used the test cases. The training split was evaluated separately and no
model was trained in this run.

GroundLens 7.1.0 at commit `8cb549a` used `groundlens_fields_v1` with
each complete response and its original source. QA included the question
and retrieved passages. Summaries used the source document and data-to-text
used the source JSON. Two local passes returned the same verdict for each
response ID. Latencies are first-pass medians of local Rust verification
after warm-up, excluding input serialization and transport.

Across both splits, 2,611 annotated answers passed and 822 unannotated
answers failed. Missing annotations do not guarantee factual correctness.
The structured results and RAGTruth use different references, so combining
them into one accuracy figure would obscure these differences.

## 7.1.0 policy bindings

We constructed statements about 300 [NYC 311 requests](https://data.cityofnewyork.us/d/erm2-nwe9/)
and 300 issuers from the [SEC Q1 2025 financial statement data](https://www.sec.gov/data-research/sec-markets-data/financial-statement-data-sets).
These are development probes. They measure behavior under a specified input
contract. They do not measure error rates on production agent answers.

| Input and policy | Cases | Correct automatic | Incorrect automatic | REVIEW |
|---|---:|---:|---:|---:|
| Original statements, built-in fields policy | 600 | 0 | 0 | 600 |
| Preselected operands and normalized fields, exact | 600 | 400 | 0 | 200 |
| NYC statements, [service policy](examples/bindings/service.yaml) | 300 | 240 | 0 | 60 |
| SEC statements, [financial policy](examples/bindings/financial.yaml) | 300 | 240 | 0 | 60 |

The first two rows and the last two combined reuse the same cases. Each
100-case task has 40 supported claims, 40 contradictions and 20 cases
with an essential field withheld. REVIEW is separate even when required.
The service tasks check closure date, status plus date, and local calendar
days between opening and closing. The financial tasks check working capital,
annual change in current assets and percentage change rounded half-up to
two decimal places. We selected consolidated USD facts from the same
10-K at the end of 2023 and 2024. The application still selects the entity,
financial periods, units and policy. The checker receives joined fields.

On a further 300 requests and 300 issuers with the same templates, 480
automatic decisions agreed with the labels and 120 cases went to review.
Rephrasing those same 600 statements without extending the policies left
only 40 automatic decisions (all correct rejections) and 560 reviews. We
used this wording test to fix ISO date fragments being treated as amounts.
It is a regression test. The pilot inputs are archived separately.

### SEC financial regression checks

The 7.1.0 development suite generated 304,248 checks from 29,246 calculations
on 9,820 filings by 3,367 issuers outside the earlier pilots. We used the
[SEC financial statement datasets](https://www.sec.gov/data-research/sec-markets-data/financial-statement-data-sets)
for Q1 2022–2026 and Q2 2024–2025. The sample uses consolidated USD facts
from annual 10-K filings with a December year-end bucket. That bucket cannot
establish an exact date. Several tests reuse each calculation.

| Controlled input | Checks | PASS | FAIL | REVIEW |
|---|---:|---:|---:|---:|
| Original wording | 58,492 | 29,246 | 29,246 | 0 |
| Grouped amounts with changed text | 40,237 | 20,119 | 20,118 | 0 |
| Reworded claims with financial grammar | 58,492 | 28,449 | 28,449 | 1,594 |
| Missing operand, altered issuer, period or currency, or extra claim | 146,230 | 0 | 0 | 146,230 |
| Published gross profit against two selected fields | 797 | 769 | 28 | 0 |

We designed the grammar after seeing the four rewordings. Three are calculation
claims. The fourth asserts what a company reported and remained under review.
The first three rows pair computed amounts with deliberately altered amounts,
with the grouping row restricted to strings that changed. These are regression
counts on generated text, not accuracy estimates for unseen agent answers.

The 28 discrepancies in the last row require investigation. A FAIL here
means disagreement with the selected subtraction. It does not establish a
filing error. Separately, we manually mapped statement lines for 18 cases
with partial or mismatched inputs and enabled [reconciliation](examples/bindings/reconciliation.yaml).
All 18 original selections went to review, including when the proposed answer
matched the partial subtraction. After correcting the operands, all 18 published
values passed and all 18 deliberately altered amounts failed. Withholding the
breakdown sent all 18 to review. These 90 diagnostic checks are outside the table.
The remaining ten discrepancies were not part of this reconciliation test.

## 7.0.0 field verification

The field policy caught contradictions at known JSON paths. On long business
descriptions it deferred most answers and approved none. For free text, more
annotated errors passed than in 6.0.5. Evaluate these trade-offs separately.

### RAGTruth · 2,700 test answers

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

#### What the checker can point to

Of the 197 Data2txt failures, 156 had an explicit structured or datetime
contradiction. Of those, 154 answers had an annotation somewhere and two did
not. In 148 of 156 answers a uniquely matched fragment overlapped a human annotation. Overlap alone cannot validate a specific explanation.
A narrower offline routing example held those 156 answers for correction and
escalated 744, including numeric failures without a field contradiction.

In a pre-existing subset of 450 answers with archived Jev decisions, 150 were
Data2txt. The 36 field contradictions in that subset received 32 FAIL and four
REVIEW from Jev. No fresh model calls were made. This comparison cannot establish
a production cost saving or superiority over a semantic judge.

### Public Jira records · controlled probes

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

### Reproduce the public field-policy run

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

See [field formats and limitations](docs/design/field-verifiers.md).

## 6.0.5 baseline

What GroundLens 6.0.5 does to the share of wrong answers that reach a user, measured on six
sets of real answers. Every number here comes from one run of the released package
(`pip install groundlens==6.0.5`), default policy, no LLM judge.

The short version:

- **On answers with figures, it helps.** On financial answers it had never seen, wrong answers
  among those it lets through fall from 11.6 % to 3.9 %. On the public LLM-AggreFact claims that
  contain numbers, from 25.4 % to 16.3 %.
- **On answers without figures, it does almost nothing.** Contracts, summaries and claims in
  plain text pass almost untouched. GroundLens checks numbers, scope and intent; it does not judge
  meaning.
- **In front of a judge, it saves calls.** On the financial set, GroundLens decides two thirds of
  the answers itself and the judge only sees the rest. Six times more answers reach the user,
  at the same error rate.

<p align="center">
<img src="docs/assets/benchmark_wrong_rate.png" alt="Wrong answers among those that reach the user, without a check and with GroundLens 6.0.5, on six sets of answers." width="100%">
</p>

### How to read the tables

- **Reach the user** means the decision was PASS. FAIL and REVIEW are held back.
- **Wrong among passed** is the share of wrong answers among those that pass. It is the number a
  team running an assistant cares about, because those are the answers its users see.
- **Caught** is the share of wrong answers that GroundLens held back.
- Intervals are 95 % Wilson intervals.
- **Development data** means answers that shaped GroundLens while it was being built. Results on
  them are reported, but they are not an independent test.

### 1. Financial answers never seen during development (FinQA)

189 answers by Claude Haiku from a RAG over FinQA 10-K pages (e5 embeddings, top 4 passages), on
multi-step questions never used while developing GroundLens. Each answer was labelled twice by a
language model against written criteria, blind to GroundLens, with a third pass on the
disagreements. Labels were frozen before GroundLens ran. Scope: the company the question names.

| | reach the user | wrong among them |
|---|---|---|
| No check | 189 | 22 (11.6 %, 7.8–17.0) |
| GroundLens 6.0.5 | 129 (68 %) | 5 (3.9 %, 1.7–8.8) |

GroundLens held back 17 of the 22 wrong answers (77 %). The price: 38 of the 110 correct answers
were held back too. Median 10.6 ms per check.

#### In front of an LLM judge

The same 189 answers were also judged by a small model (Qwen2.5-3B-Instruct), which approves an
answer when it calls it correct, or a correct refusal. In the cascade, GroundLens approves what it
passes and the judge only sees the rest.

| | calls to the judge | reach the user | wrong among them |
|---|---|---|---|
| Judge alone | 189 | 23 | 1 (4.3 %, 0.8–21.0) |
| GroundLens alone | 0 | 129 | 5 (3.9 %, 1.7–8.8) |
| GroundLens, then the judge | **60 (−68 %)** | **134** | 5 (3.7 %, 1.6–8.4) |

The small judge is safe because it approves almost nothing: 166 of the 189 answers would go to a
person. With GroundLens in front, the judge does a third of the work and six times more answers
reach the user, at the same error rate.

### 2. Public benchmarks never used during development

#### LLM-AggreFact (29,320 claim–document pairs, 11 sets, human labels)

Test split from `lytang/LLM-AggreFact`. Input: the document as source, the claim as answer.
"Wrong" is the benchmark's own label *unsupported*.

| | pairs | unsupported, no check | reach the user | unsupported among them | caught |
|---|---|---|---|---|---|
| All claims | 29,320 | 22.1 % | 95 % | 20.3 % (19.9–20.8) | 12 % |
| **Claims with a number** | 6,371 | 25.4 % | 79 % | **16.3 % (15.3–17.3)** | **49 %** |
| Claims without a number | 22,949 | 21.2 % | 100 % | 21.2 % | 0 % |

Every unsupported claim that GroundLens caught contains a number. By set:

| set | pairs | unsupported, no check | unsupported among passed | caught |
|---|---|---|---|---|
| AggreFact-CNN | 558 | 10.2 % | 10.1 % | 2 % |
| AggreFact-XSum | 558 | 48.9 % | 45.2 % | 19 % |
| ClaimVerify | 1,088 | 27.5 % | 27.2 % | 3 % |
| ExpertQA | 3,702 | 19.7 % | 19.6 % | 7 % |
| FactCheck-GPT | 1,566 | 76.0 % | 75.7 % | 6 % |
| Lfqa | 1,911 | 41.3 % | 40.4 % | 4 % |
| RAGTruth | 16,371 | 7.8 % | 7.2 % | 10 % |
| Reveal | 1,710 | 76.6 % | 69.7 % | 31 % |
| TofuEval-MediaS | 726 | 23.7 % | 23.6 % | 1 % |
| TofuEval-MeetB | 772 | 19.4 % | 18.1 % | 11 % |
| Wice | 358 | 69.0 % | 66.0 % | 13 % |

Median 4.0 ms per check. One pair out of 29,320 crashed the engine (see
[Known issues](#known-issues)); it is counted as held back.

#### RAGTruth (2,700 test responses, human span labels)

Test split from `ParticleMedia/RAGTruth`: question answering, news summaries and data-to-text,
written by six models. A response is wrong if annotators marked any hallucinated span.

| | responses | wrong, no check | reach the user | wrong among them | caught |
|---|---|---|---|---|---|
| All | 2,700 | 34.9 % | 82 % | 33.1 % (31.1–35.1) | 23 % |
| Question answering | 900 | 17.8 % | 92 % | 14.6 % | 24 % |
| Summaries | 900 | 22.7 % | 75 % | 22.3 % | 26 % |
| Data-to-text | 900 | 64.3 % | 78 % | 65.1 % | 21 % |
| Responses with a number | 2,003 | 38.5 % | 75 % | 36.9 % (34.5–39.4) | 28 % |

GroundLens holds back about a quarter of the hallucinated responses, but it also holds back one
correct response in six, so the share of wrong answers that passes barely moves. Most
RAGTruth errors are invented facts in free text, which GroundLens does not check. Median 2.5 ms
per check.

### 3. Development data

These answers shaped GroundLens 6 (which checks exist and which were removed). The results are
reported for completeness; they are not an independent test.

#### FinQA, development set (294 answers by gpt-4o-mini, labels reviewed twice)

| | reach the user | wrong among them |
|---|---|---|
| No check | 294 | 54 (18.4 %) |
| GroundLens 6.0.5 | 246 (84 %) | 28 (11.4 %, 8.0–16.0) |

Wrong here includes partial answers (a starting figure without the ratio or change asked). With
outright wrong answers only: 40 (13.6 %) without a check, 22 of 246 (8.9 %) with GroundLens.

#### Contracts, LegalBench-RAG (600 answers)

Answers from a RAG over the LegalBench-RAG contracts (NDAs, commercial agreements, mergers,
privacy policies; 400 of them by gpt-4o-mini). One labelling pass by gpt-4o with written
criteria.

| | reach the user | wrong among them |
|---|---|---|
| No check | 600 | 67 (11.2 %) |
| GroundLens 6.0.5 | 598 | 66 (11.0 %, 8.8–13.8) |

Contract answers rarely carry figures, and the usual error is citing the wrong clause, so
GroundLens has almost nothing to check.

#### EU AI Act Omnibus (80 answers, 4 languages)

20 questions on Regulation (EU) 2026/1744 in Spanish, English, French and German, answered by
gpt-4o-mini over the regulation text. Labels by a person, blind to every system.

| | reach the user | wrong among them |
|---|---|---|
| No check | 80 | 6 (7.5 %) |
| GroundLens 6.0.5 | 72 | 5 (6.9 %, 3.0–15.2) |

The wrong answers give real dates from the regulation for the wrong provision. The date exists in
the source, so the figure check accepts it. Seven answers that were not wrong were held back; four
of them because the regulation's own number (2026/1744) is not in the retrieved passages.

### Research prototype: a formal verifier in front of the judge

Not part of this package. The pilots behind the paper used a translator (Ministral 3 8B,
fine-tuned) that turns each sentence into first-order logic, and Z3 to decide whether the claim
follows. In a cascade, the verifier decides what it can and the judge only sees what the verifier
sends to review. All judge verdicts below are the ones already recorded in those pilots; no new
calls were made.

**FOLIO, original stories (179), 3 readings per sentence:**

| | calls to the judge | accuracy | false approvals | true claims approved |
|---|---|---|---|---|
| Claude Opus 5.5 alone | 179 | 0.905 | 5 | 57 of 62 |
| Verifier, then Claude | **104 (−42 %)** | **0.927** | 5 | 59 of 62 |
| gpt-6.1-sol alone | 179 | 0.821 | 5 | 49 of 62 |
| Verifier, then gpt-6.1-sol | **104 (−42 %)** | **0.911** | 6 | 56 of 62 |

**EU AI Act Omnibus (the 80 answers above), 1 reading:**

| | calls to the judge | reach the user | wrong among them |
|---|---|---|---|
| Claude alone | 80 | 67 | 2 |
| Verifier, then Claude | **51 (−36 %)** | **73** | 2 |
| gpt-6.1-sol alone | 80 | 64 | 2 |
| Verifier, then gpt-6.1-sol | **51 (−36 %)** | **69** | 2 |

The saving depends on the text. On FOLIO stories with new names it is 36–39 %. On the
counterfactual stories, where a premise was removed, it is 11–17 %, because the verifier sends
most of them to review.

### Known issues

- **One crash in 29,320 LLM-AggreFact pairs.** A document with a non-English letter made the
  numeric extractor cut a string inside a multi-byte character
  (`crates/gl-numeric/src/quantity.rs:253`) and abort the process. A fix will follow in its own
  pull request.

### What was not measured

- No comparison with other detectors (HHEM, MiniCheck, LettuceDetect) on these runs yet.
- No large LLM judge on the financial answers; only the small judge above.
- Latencies are on a 2-core machine without a GPU.
