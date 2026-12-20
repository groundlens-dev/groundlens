# Quick start

Use Python 3.10 or later and [install GroundLens](installation.md). These examples run locally without a model.

## Verify a record

A ticket says it is open. Can we tell a customer that payment was authorized?

```python
from groundlens import verify

source = ['{"status":"Open"}']
for answer in (
    "Status: Open.",
    "Status: Closed.",
    "Status: Open and payment has been authorized.",
):
    record = verify(answer, source, policy="groundlens_fields_v1")
    record.verify()  # Check the signature and hashes offline.
    print(record.decision, record.has_support, record.reasons)
```

| Decision | Any support? | What happened |
|---|---|---|
| PASS | Yes | The status matches `/status`. |
| FAIL | No | The answer says Closed. The record says Open. |
| REVIEW | Yes | Only the status is supported. The payment assertion remains unresolved. |

A PASS means the policy allowed the answer. It can occur with **zero supporting evidence**.
`record.has_support` reports whether any claim has support, even on a mixed answer.
Inspect `record.evidence` to see which claim the source supports. A signature protects record integrity.
It cannot establish that the source is correct.

Use one JSON object per source and scope the request to one entity. Plain prose does
not activate field checks. The default policy continues to focus on numeric checks.
The field grammar covers selected English and Spanish expressions. Route unfamiliar wording and
claims requiring interpretation to a reviewer or a separate judge.

## Verify an answer in Python

```{code-block} python
from groundlens import verify

record = verify(
    "The invoice total is 1,000 dollars.",
    [("invoice.pdf#p1", "The total amount due is 10,000 dollars.")],
    question="What is the invoice total?",
    locale="en",
)

print(record.decision)     # FAIL
print(record.report())     # the reviewer's view: only what needs a look
```

`verify` reads the answer, extracts the claims it can check, runs each admitted
verifier, lets the policy turn the evidence into a decision, and seals the whole
thing in a signed record. Here the numeric verifier finds that the answer's
`1,000` is supported nowhere in the source and loses to `10,000`, so the default
policy fails the answer.

## Look at the evidence

A verifier never decides. It produces evidence; the record keeps all of it.

```{code-block} python
for e in record.evidence:
    print(e.verifier_id, e.result, round(e.score, 2), e.source_text)
```

## Seal it, and prove it later

```{code-block} python
record.verify()            # recompute every hash and the signature, offline
print(record.content_hash) # repeatable with the same engine, policy and inputs
```

`record.verify()` raises if anything in the record was altered. It needs no key
material and no network: the public key travels inside the record.

## The same on the command line

```{code-block} bash
printf 'The invoice total is 1,000 dollars.' > answer.txt
printf 'The total amount due is 10,000 dollars.' > invoice.txt
printf 'What is the invoice total?' > question.txt

groundlens verify \
  --answer answer.txt \
  --source invoice.pdf#p1=invoice.txt \
  --question question.txt \
  --log records.jsonl

echo "exit code: $?"       # 1 = FAIL
groundlens record verify records.jsonl
```

## A different policy, a different decision

The engine has no opinion. Swap the policy and the same evidence can decide
differently, and both decisions are correct for their policy.

```{code-block} python
from groundlens import Policy

review_only = Policy.from_yaml("""
id: demo_review_only
version: 1.0.0
verifiers:
  required: [groundlens.numeric]
decision:
  any_contradiction_from: []
  unresolved_claims: REVIEW
  tolerate_unresolved_kinds: [word, statement]
""")

record = verify(
    "The invoice total is 1,000 dollars.",
    [("invoice.pdf#p1", "The total amount due is 10,000 dollars.")],
    policy=review_only,
)
print(record.decision)     # REVIEW
```

## Check several answers in Python

In GroundLens 7.1.0, validate a policy once and use it for all drafts in a batch.
Each item has its own sources. The records are independent.

```python
from groundlens import validate_policy, verify_batch

policy = "groundlens_calculations_v1"
info = validate_policy(policy)
if not info["valid"]:
    raise ValueError(info["errors"])

items = [
    {"answer": value, "sources": ["It is December. It happened in March."],
     "question": "How many months ago did it happen?"}
    for value in ("8", "9", "10")
]
records = verify_batch(items, policy=policy)
for record in records:
    record.verify()
    assert record.policy_hash == info["policy_hash"]
assert [r.decision for r in records] == ["FAIL", "PASS", "FAIL"]
```

See [calculation inputs](../guides/calculations.md) for the supported
formats and [MCP batch requests](../guides/mcp-server.md) for the wire format.

## Where to go next

- [Concepts](../concepts/overview.md) — what verifiers, evidence, policies and
  records actually mean.
- [Verify an answer](../guides/verify-an-answer.md) — the same task with
  paraphrases, units and multiple languages.
- [Writing policies](../guides/writing-policies.md) — build the rule that fits
  your deployment.
