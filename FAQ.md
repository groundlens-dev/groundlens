# GroundLens FAQ

Short answers to the questions people ask before they run
`pip install groundlens`. The [README](README.md) covers how to use it.

## 1. What is "AI verification infrastructure"?

The layer of your stack that checks what an AI system said against what it
was allowed to say, and keeps proof of the check.

Every serious deployment already has infrastructure for observing models
(traces, latency, token counts) and for evaluating them before release
(benchmarks, eval suites). Verification is a third thing: at the moment an
answer is produced, run independent checks on its content, decide what to do
with it under rules your organisation wrote, and keep a record that a third
party can verify later without trusting you. GroundLens is that layer: a set
of verifiers, a policy engine that interprets their evidence, and a signed
evidence record that can be linked to earlier records.

## 2. Why do I need a different infrastructure?

Think of an agentic deployment in a bank answering questions about loan agreements. You have wired in a numeric regex, an NLI model, maybe an LLM judge, and thresholds in a config file. It works. Six months later a customer disputes an answer, or an auditor samples a hundred conversations under the AI Act's record-keeping duty. You have to consider the following:

- First, the checks lived inside your process, so the only evidence they ran is your own log. The auditor has to trust your application to trust the check. That is not verification; it is your word.

- Second, the checks lived inside your dependency tree, so nobody can reproduce them. The NLI model was whatever the Hub served that day, the judge was a hosted model that has since been updated, the threshold was changed in a commit nobody remembers. The score you logged cannot be recomputed, so it cannot be contested and cannot be defended.

- Third, the rules lived in code, so "why did this fail" is a reading of your codebase at that commit, not a document a risk officer can sign.

GroundLens separates the checks, the policy and the signed record. Reviewers
can examine the evidence and identify which rules produced the decision.
The same deterministic check on the same engine version yields the same
content hash. Timestamps, record IDs and signatures can differ.

## 3. How do I integrate it?

Check the draft before sending it. This example writes a signed record and
links it to the previous entry in the same log, if one exists.

```python
from groundlens import Record, verify

record = verify(
    "Total 150 EUR",
    [("invoice", "Total 120 EUR")],
    policy="eu_ai_act_high_risk_v1",
    log="records.jsonl",
)
assert record.decision == "FAIL"
Record.verify_chain(Record.read_log("records.jsonl"))
```

Use `groundlens record verify records.jsonl` to check the chain or
`glv record verify records.jsonl` on a machine without Python.
The [quick start](docs/getting-started/quickstart.md) shows how to
inspect individual claims and distinguish PASS, REVIEW and FAIL.

## 4. Which checks are built in?

The [verifier reference](docs/concepts/verifiers.md) describes the checks.
The numeric verifier compares quantities, including currencies and physical
units. For example, `1.2 km` equals `1200 m`. It can also recompute a result
when the answer supplies supported operands. Scope checks use provenance
and intent checks compare the kind of answer with the question.

For a ticket status, a named date or opening hours, use the field policy.
For a single calculated answer such as a discount or an elapsed interval,
use the [calculation policy](docs/guides/calculations.md). It requires a
trusted operation and operands or a supported month expression. A correct
calculation alone cannot establish that the right ledger entries were selected.

## 5. Can I check several answers at once?

GroundLens 7.1 provides `verify_batch` in Python and MCP. Send 1–32 drafts
with separate sources and one shared answer policy. Python returns a list
of signed records. MCP returns ordered results and decision counts.
Use `validate_policy` to check a built-in ID or inline YAML before sending
the batch. See the [five MCP tools](docs/guides/mcp-server.md).

Versions before 6.0 also had lexical, entailment (NLI) and similarity channels
on a downloaded model. They were removed: on real answers they checked that
words were present, not that a figure was bound to the right company, year or
clause.

> The list is open. A verifier is a small interface; the ones we ship are the first set, not the only set.

## 6. How do I know which metrics composition is right for my case?

**Start from what a wrong answer costs you, not from the metric list.**

For figures in prose, start with the default policy. For a wrong company,
period or contract, supply scope and source provenance. A matching number
can still come from the wrong row within a passage. Inspect the evidence
and test realistic failures before automating a decision. Route unsupported
semantic questions to a reviewer or a separately configured judge.

Then measure what gets through. `groundlens measure` takes about fifty answers
your team labels without seeing the verdict and tells you, with an interval,
how many wrong answers your policy passed and what that costs. Before changing
the policy, `groundlens replay` shows how many past decisions would change.

Version the policy so reviewers can identify the rules behind a decision.

## 7. What exactly is a policy?

A YAML document specifies which verifiers run, which evidence can decide,
and how missing support, conflicts and contradictions affect the outcome.
GroundLens 7.1 ships four answer policies.

| Policy | Use |
|---|---|
| `groundlens_default_v1` | Numeric checks in prose |
| `groundlens_fields_v1` | Supported fields, dates and opening hours in JSON records |
| `groundlens_calculations_v1` | One calculated amount or interval |
| `eu_ai_act_high_risk_v1` | Numeric checks with regulatory mapping |

A PASS can have no supporting evidence. Inspect individual claims.
Use [policy validation](docs/guides/writing-policies.md) before deploying
a custom policy. Agent execution policies use a separate schema.

## 8. What is in an evidence record, and who can verify it?

An answer record contains input and policy hashes, the engine version,
the evidence graph, the decision and its reasons, and a signature.
Receipts can contain source excerpts. A chained record also names the
previous record hash. See [records](docs/concepts/records.md).

Anyone with the file and `pip install groundlens` can verify it, offline:
`groundlens record verify records.jsonl` recomputes every hash, every link
and every signature. The public key travels inside the record.

## 9. Does my data leave my machine or local deployment?

The base engine works locally. An optional judge receives a prompt with
source material. Signers, storage and observability integrations can send
data to configured services. A hosted MCP server processes the inputs
you send to it. Review those destinations before using confidential data.

## 10. Which languages does it handle?

Numbers: English, Spanish, Catalan, German, French, Italian, Portuguese,
Dutch and Swiss formats, with short and long scale words (`billion` versus
`billón`). An ambiguous numeral such as `1.234` under an unknown locale
keeps both readings rather than guessing. The intent check reads questions in
English and Spanish. A judge reads whatever languages your model reads.

## 11. Can I add my own verifier?

The engine is built around that. A verifier implements one trait
(`input → evidence`) and declares its determinism class; the policy then
treats it like any built-in one. Rules in YAML are the way to do this today
without writing Rust; custom checks in Python are in the design.

## 12. Should I use an LLM-as-a-judge?

Yes, as a verifier, not as an oracle. In our measurements a strong judge was
the only general checker that caught a correct-looking figure from the wrong
row or clause. GroundLens sends your own model a fixed, versioned prompt with
the policy, the scope and the provenance of every passage, and records the
model that answered and the hashes of the prompt and the reply. Its agreement
resolves nothing; its doubts send the answer to review, or to fail if the
policy says so. The shipped policies forbid it; a policy that wants it says so.
A deployment that wants a fully reproducible chain simply never enables it.

## 13. How fast is it?

The exact checks take microseconds to milliseconds per answer, on CPU, with no
model to load. With a judge, the time is your model's.

## 14. Is GroundLens 3.x still supported?

No. `proofread()`, the 3.x interface, was removed in 6.0 with the model it
needed. The 3.x tree stays at tag `v3.1.0` for reproducibility of published
numbers. See the [support policy](SECURITY.md) for maintained releases.

## 15. What is open source in this project?

The engine, the verifiers, the policy language, the record format and the
command line are Apache-2.0, and will stay so: the open-source engine is
how anyone can check our claims and how the record format earns trust. 
Verification at production scale is a commercial service: measurement on
your data, evidence packages for procurement and conformity files, policy
and regulatory mappings maintained for you, private deployment and
specialised verifiers implemented. It is built on this engine, not instead of it.
