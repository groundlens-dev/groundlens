```{image} assets/groundlens_header.png
:alt: GroundLens
:align: center
:width: 640px
```

# Deterministic Verification Engine

**Guardrails for AI-generated answers**

GroundLens checks figures, calculations, dates and selected
fields against sources and returns PASS, REVIEW or FAIL under your policy.
For AI assurance and governance, each signed record preserves the evidence,
policy hash and decision for offline inspection.

Start with [a ticket and three decisions](getting-started/quickstart.md#verify-a-record).
Read the [field verification guide](design/field-verifiers.md) before enabling
automatic decisions. A policy can allow text that no verifier understood.

```{admonition} Who this is for
Teams whose LLM answers carry figures from documents, in finance, credit,
insurance, legal or reporting, and who have to show later, to someone else,
that each answer was checked, how, and under which rule.
```

## New in 7.1.0

- [Reconcile totals](guides/calculations.md#reconcile-totals) against their components
  and check [financial wording](guides/calculations.md#financial-wording) under an explicit rule.

- [Verify a calculated result](guides/calculations.md) from two trusted
  operands or check elapsed months, days, hours and minutes.
- [Set decimal rounding and bind fields](guides/calculations.md#set-a-rounding-contract)
  to check a statement against one JSON record.
- [Validate an answer policy and check a batch](guides/mcp-server.md#validate-a-policy-and-verify-a-batch)
  in Python or MCP. Each draft gets its own signed record.

## Start here

```{code-block} bash
pip install groundlens
```

```{code-block} python
import groundlens as gl

verifier = gl.Verifier(sink=gl.sinks.jsonl("records/"))
record = verifier.check(
    answer="Revenue was €42.1 million.",
    passages=["Revenue reached €41.2 million."],
)
print(record.decision, record.reasons)
```

```{code-block} text
FAIL ['c2: groundlens.numeric contradicted: €42.1 million not in sources; nearest 41200000 EUR in ctx-0 (relative distance 0.021)']
```

No account, no API key, no model, no network. The signed record is in
`records/` before `check` returns. Then read the
[concepts](concepts/overview.md) to see what the pieces mean.

## The documentation

- **[Getting started](getting-started/installation.md)** — install, verify your
  first answer. No model is needed.
- **[Concepts](concepts/overview.md)** — verifiers, claims and evidence,
  policies, records, the execution runtime, determinism, and the EU AI Act
  mapping.
- **[Guides](guides/verify-an-answer.md)** — task-by-task walkthroughs, from
  verifying an answer to producing an evidence package for an auditor.
- **[Python API](reference/python-api.md)** — every public function and class,
  from the docstrings.
- **[Command line](reference/cli.md)** — the `groundlens` command, and `glv` for checking records without Python.
- **[Design](design/next.md)** — what changes in the next release and why, and what is built.

```{toctree}
:hidden:
:caption: Getting started

getting-started/installation
getting-started/quickstart
```

```{toctree}
:hidden:
:caption: Concepts

concepts/overview
concepts/verifiers
concepts/claims-and-evidence
concepts/scope
concepts/policies
concepts/records
concepts/runtime
concepts/determinism
concepts/eu-ai-act
```

```{toctree}
:hidden:
:caption: Guides

guides/verify-an-answer
guides/calculations
guides/verify-a-run
guides/mcp-server
guides/writing-policies
guides/sign-and-store
guides/use-a-judge
guides/measure-and-replay
guides/observability
guides/rules
guides/evidence-for-auditors
```

```{toctree}
:hidden:
:caption: Reference

reference/python-api
reference/cli
changelog
```

```{toctree}
:hidden:
:caption: Design

design/field-verifiers
design/next
```
