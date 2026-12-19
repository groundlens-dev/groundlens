# Claims and evidence

## Claims

Before any verifier runs, GroundLens breaks the answer into **claims**: the
atomic, checkable units a verifier can speak to. A claim has a kind, and the
kind decides which verifiers apply to it.

- **Numeric** claims are quantities found in the answer (amounts, percentages,
  measurements). The numeric verifier checks them.
- **Statement** claims include sentences and selected structured assertions.
  An optional [judge](../guides/use-a-judge.md) can assess sentences.
  The [calculation policy](../guides/calculations.md) treats the entire answer
  as one statement, so extra prose leads to REVIEW.
- **Temporal** claims cover named dates and opening hours under the field policy.
- **Word** claims are content words, each with its span in the answer. No
  verifier reads them; they are kept so the record lists every part of the
  answer, and the shipped policies tolerate them unresolved.

Claim extraction is deterministic and locale-aware. A claim that echoes the
question rather than asserting something new is noted, so it does not count
against the answer.

## Evidence

Each verifier returns structured **evidence** for the claims it can speak to.
Evidence carries, among other fields:

- `verifier_id` and the verifier's version, so the record names exactly what ran;
- `result` — `supported`, `contradicted`, `unsupported`, `not_applicable` or `error`;
- `score` and, where relevant, a confidence;
- `source_text` / spans — which part of which source backed or contradicted the claim;
- notes — machine-readable flags such as `exact_string_in_span`.

The point is that evidence is *kept*, not collapsed into a number. A record
holds everything every verifier said about every claim. Inspect `record.evidence` for the individual results.
{class}`groundlens.Evidence` describes an input source.

## The evidence graph

All the evidence for a verification lives in an **evidence graph**: for each
claim, the evidence every admitted verifier produced, plus any verifier
failures. Two verifiers can disagree about the same claim; the graph keeps both,
and the policy decides what a conflict means (usually REVIEW).

## No verifier decides

A verifier can say `CONTRADICTED = 0.0` or `entailment = 0.91`, but none of them
knows what that means for your deployment. That translation — from evidence to
PASS / REVIEW / FAIL — is the [policy's](policies.md) job, and only the policy's.
