<!--
SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
SPDX-License-Identifier: Apache-2.0
-->

# Architecture

This document describes how GroundLens is built: the idea it is organised
around, the layers of the pipeline, the core data contracts, the crate-by-crate
layout of the Rust workspace, and how the Python package and the command line
sit on top of it. It is the reference for anyone extending the engine, auditing
it, or embedding it in their own system.

## Where to start reading

Start with `verify` in [gl-engine](crates/gl-engine/src/lib.rs). It prepares
claims, runs the checks from `gl-verifiers`, applies `gl-policy` and seals
the result through `gl-record`. The [Python binding](crates/gl-python/src/lib.rs)
uses the same Rust engine. For execution traces, see `gl-runtime` and `gl-mcp`.

CI compares a committed invoice content hash across Linux, macOS and Windows.
The engine version is part of the signed content. A release can change the
hash even when the evidence and decision are unchanged.

## The idea in one line

GroundLens keeps five things separate that most tools blur together: the
**verifiers** that measure, the **evidence** they produce, the **policy** that
decides, the **regulatory mapping** a decision is tied to, and the **record**
that seals all of it. A verifier never decides; a policy never measures. That
separation is what makes a decision auditable: you can point at the exact
verifier that produced a signal, the exact policy that interpreted it, and the
exact rule that turned it into `PASS` / `REVIEW` / `FAIL` or `ALLOW` / `REVIEW`
/ `DENY`.

An answer check evaluates claims against sources. A run check evaluates
events against an execution policy. The two paths have separate inputs,
decisions and record schemas.

## The pipeline

```text
verification input  (question / answer / sources / metadata,  or  a run trace)
        │
        ▼
   claim / span layer          atomic claims with anchors  ·  or run events
        │
        ▼
   verifiers                    exact · symbolic · generative (your judge)
        │                       each: input → evidence, never input → truth
        ▼
   evidence graph               all evidence for all claims, conflicts kept
        │
        ▼
   policy engine                composition · scope · judge rules · risk class
        │
        ▼
   decision  +  regulatory mapping
        │
        ▼
   signed evidence record       optional link to a previous record
        │
        ▼
   optional sink                required for Verifier.check()
```

The engine runs this once. Every surface, the Python package and any future
binding, calls the same pipeline, so there is exactly one
implementation of "verify under a policy and seal the record".

## The core contracts

These are the data types the whole system is built from. They live in
`gl-core` and change rarely, because everything else depends on their shape.

**Claim.** A unit of verification anchored by byte offsets in normalized text.
Examples include a numeric quantity, a word, a statement or a temporal claim.
The [field policy](docs/design/field-verifiers.md) extracts named assertions
from record-backed answers. The [calculation policy](docs/guides/calculations.md)
uses a single statement for the entire answer. It checks a proposed result
against supplied operands or a supported month expression.

**Verifier.** A function `input → evidence`. It reports what it measured and how
sure it is; it does not decide. Every verifier declares a **determinism class**
(`exact`, `reproducible`, `non_deterministic`) and, for a model-backed verifier,
the hash of the exact model graph it uses.

**Evidence.** The structured output of one verifier for one claim: the verifier
id and version, a result (`supported`, `contradicted`, `not_applicable`,
`error`, …), a score and confidence, the source span it backed or contradicted,
a model hash where relevant, and machine-readable notes. Evidence is kept, never
collapsed into a single number.

**Evidence graph.** All the evidence for a verification, indexed by claim. Two
verifiers can disagree about one claim; the graph keeps both, and the policy
decides what a conflict means.

**Policy.** A YAML document that turns evidence into a decision: which verifiers
are required, recommended, optional, fallback or forbidden; the minimum
determinism class it will decide on; the decision
rules (what fails, what reviews, what is tolerated); and a regulatory mapping.
It can also fix the locale and rounding rule, require scope keys, define risk
classes that always go to review, and say what `PASS` means. A policy may
`extends` a shipped one and write only what differs; unknown keys are errors.
A policy has a version and a hash, the hash of the resolved policy, and the
hash goes into every record it decides.

**Record.** The sealed result: input hashes, the engine version, the evidence
graph, the policy id and hash, the decision and its reasons, the regulatory
mapping, an optional previous record hash, and a signature with the signer's public
key. A run adds its event log and gate verdict. The **content hash** covers
the normalized input hash, evidence, engine version, policy identity and decision.

## The layers of a verifier

Verifiers are grouped by the guarantee they can give, which is what a policy
reasons about through the determinism class:

| layer | example | guarantee |
|---|---|---|
| exact | `groundlens.numeric`, `groundlens.scope`, `groundlens.datetime`, `groundlens.structured`, `groundlens.arithmetic`, the execution gate | deterministic, bit-identical everywhere |
| symbolic | `groundlens.intent`, `groundlens.rules` | deterministic, bit-identical everywhere |
| generative | `llm_judge.<adapter>`, your own model | non-deterministic, recorded: model, prompt hash, reply hash |

The engine does not privilege any layer. A policy composes them: one deployment
runs numeric + scope + intent + rules and is fully deterministic; another adds
a judge and is not, but its record still names the model that answered and the
hashes of the prompt and the reply. The judge can only escalate: its agreement
resolves nothing.

## The workspace

GroundLens is a Rust workspace. Each crate has one job, and the dependency
direction runs from the contracts outward to the surfaces.

| crate | responsibility |
|---|---|
| `gl-core` | the contracts (claim, verifier, evidence, graph), canonical JSON, `content_hash`, `sha256`, error types |
| `gl-text` | Unicode normalisation, word and sentence segmentation, spans as byte offsets |
| `gl-numeric` | locale-aware parsing of numbers, currencies, percentages and physical units into base units |
| `gl-verifiers` | the built-in verifiers (`numeric`, `scope`, `intent`, `rules`, `datetime`, `structured`, `arithmetic`) and claim extraction |
| `gl-policy` | the policy schema, the linter, and `evaluate` (evidence graph → decision) |
| `gl-record` | signed, hash-chained records for answers and runs; external signatures (ECDSA P-256 from a key service); verification of a record, a chain and a set of chains; signed reports |
| `gl-runtime` | execution contracts: the run event log, the execution policy and the gate, the run audit |
| `gl-mcp` | the MCP adapter: JSON-RPC trace → run, recording hashes not content |
| `gl-engine` | the one pipeline, `verify()` and `verify_run()`, that every binding calls; the judge prompt and the reading of its reply |
| `gl-python` | the `pyo3` / `maturin` extension module (`groundlens._engine`) |
| `gl-cli` | the `glv` binary: checks records offline, for whoever has no Python |

The workspace contains eleven crates. Ten publish to crates.io. The engine
is named `groundlens`, the CLI package is `groundlens-cli` and installs
`glv`, and the other public crates use the `groundlens-` prefix.
`gl-python` is the private build target for the Python extension. The
calculation verifier lives in the existing `gl-verifiers` crate.

## The runtime and the gate

The runtime (`gl-runtime`) verifies an execution rather than a single answer. A
`VerificationRun` is an ordered, hash-chained event log: model calls,
retrievals, tool requests and their results, state reads and writes, human
approvals, actions, and policy decisions. It is pure data with no I/O; what it
stores of the world is hashes, not content.

The **gate** is an execution policy: an ordered list of rules, each matching a
tool (and optionally its server), an action, or a minimum risk class, and
carrying an effect. The first rule that matches decides; a default applies when
none does. `audit_run` rolls a finished run up to its strictest outcome and
flags **breaches**, an action that executed under a `DENY` rule or without a
required human approval. The gate is pure rule matching, `exact` like the
numeric verifier.

A run comes from what an agent already emits. `gl-mcp` ingests the JSON-RPC
messages of a Model Context Protocol session (`tools/call` and its result,
`sampling/createMessage`), correlates each request with its response, and
records hashes of the arguments and results. Recording a run needs no change to
how the agent is built.

## The judge

GroundLens ships no model and the engine never calls one. For a request with a
judge, the engine renders a fixed, versioned prompt (`groundlens.judge/1`) with
what PASS means, the scope, the question, the answer, and every passage with
its provenance, between markers the data can never contain. The caller's own
client sends it; the engine reads the reply into evidence per sentence. A reply
that is missing, late or not the JSON asked for is evidence too, and the policy
sends it to review.

## Determinism and the record

For deterministic checks the same engine, settings, policy and normalized
inputs yield the same content hash. The record ID and timestamp sit outside
that hash. A chained log links each record to its predecessor. Use separate
logs for answer and run records. See [record verification](docs/concepts/records.md).

## Surfaces

- **Python** exposes `verify`, `Verifier`, `verify_run` and the record and
  policy types. In 7.1, [verify_batch and validate_policy](python/groundlens/batch.py)
  check 1–32 drafts under one policy and preflight answer policies respectively.
  The base wheel has no mandatory Python dependencies.
- **MCP** exposes `verify_answer`, `verify_batch`, `validate_policy`,
  `verify_run` and `verify_records` in 7.1. The [Python server](docs/guides/mcp-server.md)
  exposes tools over stdio. The Rust `gl-mcp` adapter ingests execution traces.
  Batch results are independently signed and do not form a chain.
- **Command line** provides `groundlens` with the Python package and
  `glv` as a standalone offline verifier. See the [CLI reference](docs/reference/cli.md).
