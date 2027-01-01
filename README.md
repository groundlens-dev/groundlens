<!-- mcp-name: io.github.groundlens-dev/groundlens -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/groundlens-dev/groundlens/main/docs/assets/groundlens-light.png">
  <img src="https://raw.githubusercontent.com/groundlens-dev/groundlens/main/docs/assets/groundlens_header.png" alt="GroundLens" width="640">
</picture>

# Deterministic Verification Engine

[![badge](https://shieldcn.dev/badge/groundlens.dev.svg?logo=lu%3AEye&color=533afd&fontSize=14&size=sm)](https://groundlens.dev/)
[![badge](https://shieldcn.dev/badge/License-Apache%202.0-abcde3.svg?logo=apache&color=533afd&valueColor=c1cada&labelOpacity=1&size=sm)](https://github.com/groundlens-dev/groundlens/blob/main/LICENSE)

![GitHub Stars](https://www.shieldcn.dev/github/stars/groundlens-dev/groundlens.svg?variant=secondary&size=sm)
![GitHub Forks](https://www.shieldcn.dev/github/forks/groundlens-dev/groundlens.svg?variant=secondary&size=sm)
![Watchers](https://www.shieldcn.dev/github/watchers/groundlens-dev/groundlens.svg?variant=secondary&size=sm)
![CI](https://www.shieldcn.dev/github/ci/groundlens-dev/groundlens.svg?variant=secondary&size=sm)
[![Release](https://www.shieldcn.dev/github/release/groundlens-dev/groundlens.svg?size=sm)](https://pypi.org/project/groundlens)

[![Awesome LLM Projects](https://awesome-llm.su/badge/groundlens-dev/groundlens.svg)](https://awesome-llm.su/en/projects/groundlens-dev/groundlens)
<br>

<p align="center">Check figures, calculations, dates and structured fields against sources. No second LLM. Apply your policy and keep signed evidence for AI assurance and governance.</p>


<br>

<p align="center">
  <a href="https://groundlens.dev/playground/"><img src="https://raw.githubusercontent.com/groundlens-dev/groundlens/main/docs/assets/open-playground.svg" width="232" height="52" alt="Open Playground"></a>&nbsp;
  <a href="https://groundlens.dev/assessment/"><img src="https://raw.githubusercontent.com/groundlens-dev/groundlens/main/docs/assets/run-assessment.svg" width="232" height="52" alt="Run an assessment"></a>
</p>

</div>

<br>

<table>
  <tr>
    <td rowspan="4" valign="middle" width="50%">
      <h3>🤔 Already running an LLM&#8209;as&#8209;judge?</h3>
      Keep it. With a judge-enabled policy, GroundLens runs the exact checks first. A <b>FAIL</b> stops the call to the judge. Your judge only sees the answers the exact checks could not reject.
    </td>
    <td><b>Deterministic</b></td>
    <td><sub>Exact&nbsp;checks&nbsp;first,&nbsp;no&nbsp;LLM&nbsp;judge&nbsp;needed</sub></td>
  </tr>
  <tr>
    <td><b>Provable</b></td>
    <td><sub>PASS,&nbsp;REVIEW&nbsp;or&nbsp;FAIL,&nbsp;with&nbsp;a&nbsp;signed&nbsp;record</sub></td>
  </tr>
  <tr>
    <td><b>Measured</b></td>
    <td><sub>Measure&nbsp;the&nbsp;error&nbsp;rate&nbsp;of&nbsp;what&nbsp;passes,&nbsp;on&nbsp;your&nbsp;answers</sub></td>
  </tr>
  <tr>
    <td><b>Portable</b></td>
    <td><sub>Rust&nbsp;engine:&nbsp;the&nbsp;same&nbsp;content&nbsp;hash&nbsp;for&nbsp;identical&nbsp;checks</sub></td>
  </tr>
</table>

<br>

<div align="center">

<p align="center"><sub>Works with</sub><br><br>

</p>

[![Langfuse](https://shieldcn.dev/badge/Work%20with-Langfuse-533afd.svg?size=sm&logo=data%3Aimage%2Fsvg%2Bxml%2C%3Csvg+xmlns%3D%27http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%27+fill%3D%27currentColor%27+fill-rule%3D%27evenodd%27+style%3D%27flex%3Anone%3Bline-height%3A1%27+viewBox%3D%270+0+24+24%27%3E%3Ctitle%3ELangfuse%3C%2Ftitle%3E%3Cpath+d%3D%27M6.7+13.2q2.8+0+4+.6l1.3.8.4.3q1.5+1.3+3.5+1l.6-.1a6+6+0+0+1+2.5.2h.3l1.4.7.3.2-.2.1a6+6+0+0+1-4+2+6+6+0+0+1-4-1h.1l-.3-.3-.4-.3-.2-.1-.3-.2q-1.8-.9-3.1-1.2l-.8-.2h-.2l-.8-.3-.2-.2-.3-.1-.6-.6-.1-.2-.1-.2-.2-.7v-.1h1.4m-5.5+1.3.3+1v.2l.7+1.2-1.5+1v-3.1zm21.1-4v.4h.1v2.4l-.1.4a10+10+0+0+0-3-1v-.2l.1-.7v-.5l2.5-.7zM12.1+6q1.8-1.5+4.6-1.4a6+6+0+0+1+2.7.9l.2.1+1+1+.2.2h-.2l-.2.2-.7.3-.5.2a6+6+0+0+1-2.7.2q-1.5-.4-2.9.4l-1.1.8-.3.3-.2.2-.4.4-1+.7q-1.2.6-4+.4h-1v-.3l.6-.7q.3-.5.8-.7l.2-.1.1-.1h.1l.3-.1L9.2+8A14+14+0+0+0+12+6zM.7+6.3l.3.3.8.6.4.2-.2.2-.4.9-.1.3-.2.5v.2L.6+9z%27%2F%3E%3Cpath+d%3D%27M7.6+5a6+6+0+0+1+3.2+1h.3l-.2.3-2.7+1.6V8l-.4.1-.3.2-.7.3A4+4+0+0+0+4.5+12v1q0+.5.3+1.4l.1.2.3.3.6.7.3.1+1.4.7.8.1+3.4+1.3.1.2h-.1c-.7.6-2.3+1.6-4.5+1.4a6+6+0+0+1-2.6-.9A6+6+0+0+1+3+17l-.1-.2A8+8+0+0+1+1.8+14l-.1-.4a9+9+0+0+1+0-2.9v-.6l.2-.4v-.3l1-1.8.2-.4q1.5-1.9+4-2.1zm7.9+8h2.2l.5.1h.7l3+1.1.5.2.7.5.3.2v2.6l-.2-.1-1.5-1-.2-.1-.1-.1a7+7+0+0+0-2.3-1.1H19a7+7+0+0+0-2.4-.2h-.2l-.2.1h-.3c-1.3.3-2.4-.3-3-.8l-.3-.2.2-.2.8-.5q.8-.3+2-.4m7.8-7v3.1l-1.8+1-.7.1-1.6.4H19l-.9.1h-.3q-2.7.1-4.1-.4l-.2-.1-.8-.4-.1-.1.3-.4.2-.1.5-.5q1.4-.8+2.8-.5h.3a7+7+0+0+0+2.5-.2h.3L20+8l.5-.2.6-.4h.1z%27%2F%3E%3C%2Fsvg%3E)](#langfuse) &nbsp;&nbsp; 
[![Grafana](https://shieldcn.dev/badge/Work%20with-Grafana-533afd.svg?size=sm&logo=grafana)](#grafana-and-opentelemetry) &nbsp;&nbsp; 
[![Openclaw](https://shieldcn.dev/badge/Work%20with-Openclaw-533afd.svg?size=sm&logo=data%3Aimage%2Fsvg%2Bxml%2C%3Csvg+xmlns%3D%27http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%27+style%3D%27flex%3Anone%3Bline-height%3A1%27+viewBox%3D%270+0+24+24%27%3E%3Ctitle%3EOpenClaw%3C%2Ftitle%3E%3Cpath+fill%3D%27url%28%2523lobe-icons-open-claw-0-_R_0_%29%27+d%3D%27M12+2.6c-6.3+0-9.5+5.2-9.5+9.5s3.2+8.4+6.3+9.5v2H11v-2s1.1.4+2.2+0v2h2v-2c3.2-1.1+6.4-5.3+6.4-9.5S18.3+2.6+12+2.6%27%2F%3E%3Cpath+fill%3D%27url%28%2523lobe-icons-open-claw-1-_R_0_%29%27+d%3D%27M3.6+10C.4+8.9-.7+11+.4+13s3.2+1+4.2-1q.7-2.2-1-2.1%27%2F%3E%3Cpath+fill%3D%27url%28%2523lobe-icons-open-claw-2-_R_0_%29%27+d%3D%27M20.4+10c3.2-1.1+4.3+1+3.2+3.1s-3.2+1-4.2-1c-.6-1.5+0-2.1+1-2.1%27%2F%3E%3Cpath+fill%3D%27%2523ff4d4d%27+d%3D%27M5.5+1.9q.7-.5+1.6+0+.8.4+2+1.5a.3.3+0+0+1-.5.4L7+2.5q-.7-.3-1+0a.3.3+0+0+1-.4-.6m11.4+0q.9-.4+1.6+0a.3.3+0+0+1-.3.5h-1l-1.8+1.4a.3.3+0+1+1-.5-.4q1.1-1+2-1.5%27%2F%3E%3Cpath+fill%3D%27%2523050810%27+d%3D%27M8.8+9.1a1.3+1.3+0+1+0+0-2.5+1.3+1.3+0+0+0+0+2.5m6.4+0a1.3+1.3+0+1+0+0-2.5+1.3+1.3+0+0+0+0+2.5%27%2F%3E%3Cpath+fill%3D%27%252300e5cc%27+d%3D%27M9+8.2A.5.5+0+1+0+9+7a.5.5+0+0+0+0+1m6.4+0a.5.5+0+1+0+0-1+.5.5+0+0+0+0+1%27%2F%3E%3C%2Fsvg%3E&logoColor=c9d3e3)](#openclaw)

[![badge](https://shieldcn.dev/badge/Add%20to-Cursor-533afd.svg?size=sm&logo=cursor)](https://cursor.com/en/install-mcp?name=groundlens&amp;config=eyJjb21tYW5kIjoidXZ4IiwiYXJncyI6WyItLWZyb20iLCJncm91bmRsZW5zW21jcF0iLCJncm91bmRsZW5zIiwibWNwIl19) &nbsp;&nbsp; 
[![badge](https://shieldcn.dev/badge/Add%20to-VS%20Code-533afd.svg?size=sm&logo=ri%3ATbBrandVscode)](https://vscode.dev/redirect/mcp/install?name=groundlens&amp;config=%7B%22command%22%3A%22uvx%22%2C%22args%22%3A%5B%22--from%22%2C%22groundlens%5Bmcp%5D%22%2C%22groundlens%22%2C%22mcp%22%5D%7D) &nbsp;&nbsp; 
[![badge](https://shieldcn.dev/badge/Setup-Claude%20Code-533afd.svg?size=sm&logo=claude)](#mcp)


</div>

<br>

## Quick start

Python 3.10 or later. The base package runs locally without a model, API key or additional Python dependencies.

```bash
python -m pip install --upgrade groundlens
```

```python
from groundlens import verify

# The ticket confirms its status. Does it also confirm payment authorization?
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

<div align="center">

<br><br>
Using GroundLens in Langfuse
  
<img src="https://raw.githubusercontent.com/groundlens-dev/groundlens/main/docs/assets/langfuse.gif" alt="Langfuse: the GroundLens checks of a credit assistant filtered by level, a FAIL opened with its reasons, its score and the duration of each verifier." width="100%">

</div>

<br>

## Tests

### Controlled checks on structured data

| Dataset | Checks | Correct automatic decisions | Incorrect automatic decisions | Sent to review | Median latency |
|---|---:|---:|---:|---:|---:|
| SEC<sup>1></sup> | 1,000,000 | 382,260 | 0 | 617,740 | 0.164 ms |
| Public Jira<sup>2</sup> | 200,000 | 128,000 | 0 | 72,000 | 0.170 ms |
| NYC 311<sup>3</sup> | 200,000 | 128,000 | 0 | 72,000 | 0.259 ms |
| FinQA<sup>4</sup> | 1,344 | 1,344 | 0 | 0 | 0.102 ms |

> **Sources and sampling.** [SEC<sup>1</sup>](https://www.sec.gov/data-research/sec-markets-data/financial-statement-data-sets) uses ten variants of each of 100,000 calculations from 79,241 annual 10-K and quarterly 10-Q filings in the U.S. Securities and Exchange Commission’s financial statement datasets.
> [Public Jira<sup>2</sup>](https://doi.org/10.5281/zenodo.15719919) uses one claim per issue from 50,000 tickets each in the Apache, Jira, Mojang and Red Hat collections of *The Public Jira Dataset*.
> [NYC 311<sup>3</sup>](https://data.cityofnewyork.us/d/erm2-nwe9) uses one claim per closed service request from New York City’s open data portal, sampled in January and July of 2021–2025.
> [FinQA<sup>4</sup>](https://github.com/czyssrs/FinQA) uses four candidate answers per question for 336 single-step financial report questions from the development and test splits, with the operation and operands supplied.

<br>

> [!NOTE]
> These checks use controlled claims and reference decisions. Only PASS and FAIL count as automatic decisions. REVIEW includes missing evidence and unsupported wording. The results describe these test cases and do not estimate accuracy on unrestricted model output.

<br>

### Natural-language answers from RAGTruth

| Task | Answers | Automatic matches | Automatic mismatches | Sent to review | Median latency |
|---|---:|---:|---:|---:|---:|
| Question answering | 5,934 | 4,243 | 1,472 | 219 | 0.604 ms |
| Summarization | 5,658 | 3,710 | 1,788 | 160 | 0.677 ms |
| Data-to-text | 6,198 | 1,368 | 173 | 4,657 | 1.470 ms |

> **Source and interpretation.** [RAGTruth](https://github.com/ParticleMedia/RAGTruth/tree/main/dataset) contains 17,790 original answers from six models across 2,965 sources. This replay covers all 2,700 test and 15,090 training answers. A match means PASS without an annotated hallucination or FAIL with at least one annotated span. REVIEW is separate. A matching verdict alone cannot show whether GroundLens found the annotated passage.

<br>

> [!NOTE]
> The field policy approved 9,962 answers, including 2,611 with annotated hallucinations. For data-to-text it approved none. These results measure agreement with human annotations on free text and should be read separately from the controlled checks above.

<br>

## Verify a calculation with GroundLens 7.1.0

> [!IMPORTANT]
> These examples require the 7.1.0 code on this branch. Check the [installed version](https://groundlens.readthedocs.io/en/latest/getting-started/installation.html) before using the calculation or batch APIs. The package on PyPI can lag behind this branch.

An agent reports an increase of 94. The ledger contains only the two balances.
Supply the operation and both amounts in the same unit from a trusted source.

```python
import json
from groundlens import validate_policy, verify_batch

policy = "groundlens_calculations_v1"
info = validate_policy(policy)
if not info["valid"]:
    raise ValueError(info["errors"])

ledger = json.dumps({"operation": "subtract", "left": "5829", "right": "5735"})
items = [{"answer": value, "sources": [ledger]} for value in ("94", "99", "104")]
for record in verify_batch(items, policy=policy):
    record.verify()
    print(record.decision, record.evidence[0].rationale)
```

Only 94 passes. Both alternatives fail. The evidence shows the calculation.
The caller selects the trusted rows, units and operation. A custom policy can
map JSON fields, bind a statement to a formula and set decimal rounding.
See the [service](https://github.com/groundlens-dev/groundlens/blob/main/examples/bindings/service.yaml)
and [finance](https://github.com/groundlens-dev/groundlens/blob/main/examples/bindings/financial.yaml) examples.

**What if the arithmetic is right but the agent used a subtotal?** Suppose
revenue is 1,200 USD and costs include 400 USD in direct expenses and 100 USD
in amortization. If the source lists total costs of only 400 USD, the
[reconciliation policy](https://github.com/groundlens-dev/groundlens/blob/main/examples/bindings/reconciliation.yaml)
returns REVIEW for a profit of 800 USD. With the verified total of 500 USD,
the same answer fails and “Gross profit amounted to 700 USD.” passes.

[Bind the issuer, date and currency](https://github.com/groundlens-dev/groundlens/blob/main/examples/bindings/scoped.yaml)
from trusted metadata. The optional English grammar covers specific financial
statements. The application supplies the accounting breakdown.

[See all operations and date examples](https://groundlens.readthedocs.io/en/latest/guides/calculations.html).

A batch checks 1–32 independent drafts under one policy. Python returns signed records in input order.
Each item has its own sources. The records do not form a chain.

<br>

## Store a signed record

```python
import groundlens as gl

verifier = gl.Verifier(sink=gl.sinks.jsonl("records/"))
record = verifier.check(answer="Revenue was €42.1 million.", passages=["Revenue reached €41.2 million."])
print(record.decision, record.reasons)
```

```text
FAIL ['c2: groundlens.numeric contradicted: €42.1 million not in sources; nearest 41200000 EUR in ctx-0 (relative distance 0.021)']
```

With a sink, `check()` stores the signed record before returning. Use `verify()` for an individual check without automatic storage.

<br>

## Integrations

### Langfuse

<details>
<summary><b>Trace decisions and evidence</b> · <code>pip install "groundlens[langfuse]"</code></summary>

```python
import groundlens as gl
from langfuse import get_client
verifier = gl.Verifier(sink=gl.sinks.jsonl("records/"), observers=[gl.integrations.langfuse(get_client())])
```

Call `check` inside the observation that produced the answer, and its trace gets:

- **Score `groundlens.decision`:** categorical, `PASS`, `REVIEW` or `FAIL`, on the check and on its trace. Filter traces by it, chart it, export it.
- **Evidence:** inspect `has_support` in the observation and score metadata. A single supported claim can coexist with REVIEW or FAIL.
- **Observation `groundlens.check`:** type `guardrail`. The reasons are its status message, one per line. Its level follows Langfuse's own scale: `PASS` is `DEFAULT`, `REVIEW` is `WARNING`, `FAIL` is `ERROR`.
- **Metadata of the check:** decision, reason codes (`groundlens.scope.contradicted`), policy, and the id and hash of the signed record behind it.
- **Judge:** a `generation` observation with the model name, next to your own model calls.
- **Spans:** one per verifier, plus the store, each with its duration. Log View shows them in milliseconds.
- **SDK:** Python v3 and v4. Tested on Langfuse Cloud and self-hosted Langfuse 4.58.

</details>

### Grafana and OpenTelemetry

<details>
<summary><b>Monitor checks and alerts</b> · <code>pip install "groundlens[otel]"</code></summary>

```python
import groundlens as gl

verifier = gl.Verifier(sink=gl.sinks.jsonl("records/"), observers=[gl.integrations.otel()])
```

Spans and metrics go through the providers your application already configured: Tempo, Prometheus, or any OpenTelemetry backend.

- **Metrics:** `groundlens_decisions_total{decision, policy}`, `groundlens_reasons_total{reason, decision, policy}`, `groundlens_support_total{decision, policy, has_support}`, `groundlens_check_duration_seconds{stage, policy}` with stage `total`, `engine`, `judge`, `sign`, `store`.
- **Spans:** `groundlens.check` with `groundlens.decision`, `groundlens.reasons`, record id and hash; children per verifier, the judge (`gen_ai.*`) and the store.
- **Dashboard:** use *PASS by supporting evidence* to spot approvals with no supported claims. `gl.integrations.grafana_dashboard()` returns the path of its JSON; import it in **Dashboards → New → Import**.
- **PromQL, share of answers that failed:**

  ```promql
  sum(rate(groundlens_decisions_total{decision="FAIL"}[15m])) / sum(rate(groundlens_decisions_total[15m]))
  ```

- **Alert when more than 5 % fail:**

  ```yaml
  - alert: GroundLensFailRateHigh
    expr: sum(rate(groundlens_decisions_total{decision="FAIL"}[15m])) / sum(rate(groundlens_decisions_total[15m])) > 0.05
    for: 10m
  ```

- **Try it:** `docker run -p 3000:3000 -p 4318:4318 grafana/otel-lgtm`, then `python examples/observability/credit_copilot.py grafana --minutes 5`. Tested on Grafana 12 with Tempo and Prometheus.

</details>

### MCP

<details>
<summary><b>Claude Code, Codex, Cursor and VS Code</b> · <code>uvx --from "groundlens[mcp]" groundlens mcp</code></summary>

GroundLens 7.1.0 exposes five read-only tools over stdio. Check one draft with `verify_answer` or up to 32 with `verify_batch`. Preflight an answer policy with `validate_policy`, evaluate a raw trace with `verify_run` or inspect a signed log with `verify_records`. Needs [uv](https://docs.astral.sh/uv/).

[Browse the tool schemas on Glama](https://glama.ai/mcp/servers/groundlens-dev/groundlens) for the version Glama last inspected. For the installed version, check the tools your client lists.

[![Add to Cursor](https://raw.githubusercontent.com/groundlens-dev/groundlens/main/docs/assets/install-cursor.svg)](https://cursor.com/en/install-mcp?name=groundlens&config=eyJjb21tYW5kIjoidXZ4IiwiYXJncyI6WyItLWZyb20iLCJncm91bmRsZW5zW21jcF0iLCJncm91bmRsZW5zIiwibWNwIl19)
[![Install in VS Code](https://raw.githubusercontent.com/groundlens-dev/groundlens/main/docs/assets/install-vscode.svg)](https://vscode.dev/redirect/mcp/install?name=groundlens&config=%7B%22command%22%3A%22uvx%22%2C%22args%22%3A%5B%22--from%22%2C%22groundlens%5Bmcp%5D%22%2C%22groundlens%22%2C%22mcp%22%5D%7D)

In GroundLens 7, call `verify_answer` with `policy="groundlens_fields_v1"`
for scoped JSON records. Check `has_support` and individual evidence entries
before acting on a PASS. [Cursor, VS Code and MCP examples](https://groundlens.readthedocs.io/en/latest/guides/mcp-server.html).

- **Claude Code** — the plugin pins its own server version. Check the [plugin configuration](https://github.com/groundlens-dev/groundlens/blob/main/plugins/groundlens/.mcp.json) before relying on 7.1.0 tools.

  ```bash
  claude plugin marketplace add groundlens-dev/groundlens
  claude plugin install groundlens@groundlens
  ```

- **Codex:**

  ```bash
  codex mcp add groundlens -- uvx --from "groundlens[mcp]" groundlens mcp
  ```

- **Any MCP client** (Claude Desktop, Windsurf, Zed...):

  ```json
  { "mcpServers": { "groundlens": { "command": "uvx", "args": ["--from", "groundlens[mcp]", "groundlens", "mcp"] } } }
  ```

  With the package installed (`pip install "groundlens[mcp]"`), `"command": "groundlens-mcp"` is enough.

</details>

### OpenClaw

<details>
<summary><b>Install the verification skill</b> · <code>clawhub install groundlens</code></summary>

[A skill on ClawHub](https://clawhub.ai/javihaus/groundlens), the skill registry of [OpenClaw](https://github.com/openclaw/openclaw). Before your assistant sends an answer with figures taken from your documents, it runs `groundlens verify` on its draft:

- **PASS:** apply your release policy and check the evidence required for this use case.
- **FAIL:** correct the conflicting value from the source and check again.
- **REVIEW:** identify the unresolved claim and request evidence or human review.

Runs on your machine, with no API key and no second model. The skill is in [`plugins/groundlens/skills/groundlens`](https://github.com/groundlens-dev/groundlens/blob/main/plugins/groundlens/skills/groundlens/SKILL.md), the same one the Claude Code plugin uses. OpenClaw can also use the [MCP server](#mcp) directly, with `openclaw mcp add`.

</details>

### Storage

<details>
<summary><b>Keep signed records</b> · <code>sink=</code></summary>

`check()` returns only after the signed record is stored. If it cannot be stored, `check()` raises and no decision comes back. Each sink keeps a chain: every record carries the hash of the one before it.

| Sink | What you pass | How it stays append-only |
|---|---|---|
| `gl.sinks.jsonl("records/")` | a directory or a `.jsonl` path | one JSON line per record, flushed to disk and locked on every write. For development and single machines |
| `gl.sinks.s3_object_lock(boto3.client("s3"), "bucket")` | your S3 client and a bucket created with Object Lock | one object per record, written only if absent; `retain_days=` adds a retention date (`COMPLIANCE` mode by default) |
| `gl.sinks.azure_blob(container_client)` | an `azure.storage.blob.ContainerClient` | one blob per record, never overwritten; give the container a time-based immutability policy |
| `gl.sinks.postgres(psycopg.connect(...))` | any DB-API connection | one row per record; the table is created if missing, and its keys stop a position from being written twice or a chain from forking |

```python
import boto3
import groundlens as gl

# Supply your KMS key_id and Object Lock bucket.
verifier = gl.Verifier(
    signer=gl.signers.aws_kms(boto3.client("kms"), key_id),           # the key never leaves KMS
    sink=gl.sinks.s3_object_lock(boto3.client("s3"), "audit-records", retain_days=3650),
)
```

Several processes: give each its own chain (`chain="worker-3"`) and verify them together with `groundlens record verify`. GroundLens depends on none of these SDKs: you pass the client you already use. Postgres, S3 Object Lock, AWS KMS, Azure Blob and PKCS#11 are tested in CI against real software (Postgres, MinIO, LocalStack, Azurite, SoftHSM); Azure Key Vault has no emulator and is experimental.

</details>

<br>

## LLM-as-a-judge

The exact checks can flag incorrect figures, arithmetic errors, mismatched entities and unexpected units. A reconciliation rule can expose a partial amount used as a total. Deciding which row an unstructured passage refers to may still require a model that reads the text, the **judge**. GroundLens ships no model; you pass the client you already use.

```python
import groundlens as gl
from openai import OpenAI

verifier = gl.Verifier(
    "credit_judge.yaml",                                       # save the example policy below first
    judge=gl.judges.openai_compatible(OpenAI(), "gpt-4.1"),
    sink=gl.sinks.jsonl("records/"),
)
```

| Adapter | Client |
|---|---|
| `gl.judges.openai_compatible(client, model)` | `openai.OpenAI`, or any server with the same API: vLLM, Ollama, your gateway (`base_url=`) |
| `gl.judges.azure_openai(client, deployment)` | `openai.AzureOpenAI` |
| `gl.judges.bedrock(client, model_id)` | `boto3.client("bedrock-runtime")` |

The shipped policies forbid a judge. Save this example as `credit_judge.yaml` before running the code above.

```yaml
id: credit_judge
version: 1.0.0
extends: eu_ai_act_high_risk_v1
verifiers:
  forbidden: []          # allow llm_judge.*
judge:
  required: true         # no judge, or a judge that fails: REVIEW
  contradicted: REVIEW   # or FAIL
  unsupported: REVIEW
```
> [!TIP]
> The judge can escalate, never pass. It labels each sentence `supported`, `unsupported`, `contradicted` or `uncertain`. `supported` resolves nothing on its own, so a judge that is wrong, or that a passage has talked into agreeing, cannot let through an answer the exact checks fail. A timeout, an error or a malformed reply is `REVIEW`.

> [!TIP]
> You see exactly what it is sent. One prompt per answer, from a fixed template (`groundlens.judge/1`): what PASS means for you, the scope, the question, the answer and every passage with its provenance. Passages sit between markers they cannot contain, so text inside them is data, not instructions. `groundlens judge show-template` prints the exact prompt before anything is sent anywhere.

> [!TIP]
>The record keeps the trail. The template id, the hash of the prompt, the model the provider says answered and the hash of its reply, with each sentence's label, the passages it cited and its one-line reason. In Langfuse the judge appears as a `generation`, next to your own model calls.

<br>

## Architecture

GroundLens splits verification into five parts that never mix: **claims**, **verifiers**, **evidence**, **policy** and **record**.

1. The policy determines which **claims** to extract. Spans use byte offsets in normalized text. The calculation policy treats the entire answer as one claim.
2. **Verifiers** examine each claim against the passages and return evidence (`supported`, `contradicted`, `unsupported`), never a verdict. The built-in checks cover numbers, scope, intent, structured fields, dates, arithmetic and user rules. The judge, if you connect one, is the model you already use, asked through a fixed template.
3. The **evidence graph** keeps what each verifier said about each claim, and where they disagree.
4. The **policy**, a YAML file you own, turns evidence into a decision: `PASS`, `REVIEW` or `FAIL`, with reasons.
5. The **record** holds the input hash, the evidence, the policy hash, the decision and a signature. A configured sink links each new record to its predecessor. Independent checks have no predecessor.

The engine is Rust, shipped as a Python wheel (abi3, Python 3.10+), with a standalone `glv` binary that checks records without Python. It runs in your process: no server, no network, no runtime dependencies. From Rust, `cargo add groundlens`; for the binary, `cargo install groundlens-cli`.

<br>

## Parameters

Use `Verifier.check()` for a stored decision or `verify()` for a standalone signed record.
See the [Python API](https://groundlens.readthedocs.io/en/latest/reference/python-api.html) for the full signatures.

<!-- python-parameters:start -->
`EvidenceArg` accepts a string or a sequence of strings, `(id, text)` pairs,
`(id, text, provenance)` triples, `Evidence` objects or mappings with `id`
and `text`. Supply provenance as a mapping of strings when checking scope.

<!-- verifier:start -->
### `Verifier()`

Only `policy` can be positional. Configure the verifier once per application.

| Parameter | Type | Default | Description |
|---|---|---|---|
| `policy` | `Policy or str or Path or None` | `None` | A Policy object, built-in ID, YAML text or path. None selects `groundlens_default_v1`. |
| `signer` | `Signer or LocalKey or None` | `None` | Local key, AWS KMS, Azure Key Vault or PKCS#11. None creates a fresh key per record. |
| `sink` | `Sink or None` | `None` | Required for `check()`. Choose JSONL, S3 Object Lock, Azure Blob or Postgres. |
| `judge` | `Judge or None` | `None` | Optional OpenAI-compatible, Azure OpenAI or Bedrock judge, subject to policy. |
| `locale` | `str` | `'und'` | Number format, e.g. `en` or `es`. A policy setting takes precedence. |
| `rounding` | `str` | `'within_last_digit'` | Compare recomputed figures using `within_last_digit`, `half_up` or `half_even`. Policy wins. |
| `units` | `bool` | `True` | Compare quantities including scale, currency, percent and physical units. |
| `derive` | `bool` | `True` | Recompute figures from supported operands in the answer. |
| `rules` | `Sequence[str or Path or Mapping]` | `()` | Symbolic rule sets supplied as YAML or JSON file paths or mappings. |
| `observers` | `Sequence[Observer]` | `()` | Report stored checks to Langfuse, OpenTelemetry or custom observers. |
<!-- verifier:end -->

<!-- check:start -->
### `Verifier.check()`

All arguments are keyword-only. The verifier must have a sink. Use `seal()` for separate storage.

| Parameter | Type | Default | Description |
|---|---|---|---|
| `answer` | `str` | `required` | The answer to verify. |
| `passages` | `EvidenceArg` | `required` | Sources in any of the EvidenceArg formats above. |
| `question` | `str or None` | `None` | Original question for the intent check. Never used as evidence. |
| `scope` | `Mapping[str, str] or None` | `None` | Match source provenance against request keys such as entity or year. |
| `risk_class` | `str or None` | `None` | Policy category that can require human review. |
| `metadata` | `Mapping[str, str] or None` | `None` | String pairs such as trace IDs, hashed into the record. |
<!-- check:end -->

<!-- verify:start -->
### `verify()`

Only `answer` and `evidence` can be positional. Each call returns a signed record.

| Parameter | Type | Default | Description |
|---|---|---|---|
| `answer` | `str` | `required` | The answer to verify. |
| `evidence` | `EvidenceArg` | `required` | Sources in any of the EvidenceArg formats above. |
| `policy` | `Policy or str or Path or None` | `None` | A Policy object, built-in ID, YAML text or path. None selects `groundlens_default_v1`. |
| `question` | `str or None` | `None` | Original question for the intent check. Never used as evidence. |
| `locale` | `str` | `'und'` | Number format, e.g. `en` or `es`. A policy setting takes precedence. |
| `rules` | `Sequence[str or Path or Mapping]` | `()` | Symbolic rule sets supplied as YAML or JSON file paths or mappings. |
| `signing_key` | `str or None` | `None` | Hex-encoded 32-byte Ed25519 seed. Omit for an ephemeral key. |
| `previous` | `Record or str or None` | `None` | Previous record or record hash. Overrides automatic log chaining. |
| `log` | `str or Path or None` | `None` | Append to a JSON Lines file and use its last record when `previous` is omitted. |
| `units` | `bool` | `True` | Compare quantities including scale, currency, percent and physical units. |
| `declared_precision` | `bool` | `False` | Allow numeric matches at the declared precision. |
| `percent_as_fraction` | `bool` | `False` | Allow a percentage to match its equivalent fraction. |
| `derive` | `bool` | `True` | Recompute figures from supported operands in the answer. |
| `rounding` | `str` | `'within_last_digit'` | Compare recomputed figures using `within_last_digit`, `half_up` or `half_even`. Policy wins. |
| `metadata` | `Mapping[str, str] or None` | `None` | String pairs such as trace IDs, hashed into the record. |
| `scope` | `Mapping[str, str] or None` | `None` | Match source provenance against request keys such as entity or year. |
| `risk_class` | `str or None` | `None` | Policy category that can require human review. |
<!-- verify:end -->

<!-- python-parameters:end -->

<!-- policy:start -->
### Policy YAML

These are top-level answer-policy keys before inheritance. With `extends`, maps merge by key and lists replace inherited lists. Always supply your own `id` and `version`.

| Parameter | Type | Default | Description |
|---|---|---|---|
| `id` | `string` | `required` | Unique name recorded with the decision. |
| `version` | `string` | `required` | Version of your own policy. |
| `extends` | `string` | `unset` | Name of a shipped baseline. |
| `description` | `string` | `''` | Explain what the policy checks. |
| `pass_means` | `string` | `unset` | State what a PASS permits in your application. |
| `locale` | `string` | `unset` | Override the request’s number format. |
| `rounding` | `string` | `unset` | Override the numeric verifier’s rounding rule. |
| `field_map` | `mapping` | `{}` | Bind named fields to JSON source values. |
| `derived` | `list` | `[]` | Define formulas, operands and per-rule rounding. |
| `calculation_rounding` | `mapping` | `unset` | Set decimal places and rounding mode for the calculation verifier. |
| `scope` | `mapping` | `unset` | Require provenance keys and specify the missing-scope decision. |
| `risk_classes` | `mapping` | `unset` | Define routine and mandatory-review categories. |
| `verifiers` | `mapping` | `empty lists` | Select required, recommended, optional, fallback and forbidden checks. |
| `determinism` | `mapping` | `minimum_to_decide: reproducible` | Set the minimum determinism for deciding evidence. |
| `decision` | `mapping` | `DecisionRules defaults` | Route contradictions, unsupported claims, unresolved claims and conflicts. |
| `judge` | `mapping` | `unset` | Set judge requirements and escalation rules. |
| `regulatory_mapping` | `list` | `[]` | Associate decisions with controls, frameworks and articles. |

With no `decision` block or baseline, contradictions from `groundlens.numeric`
and `groundlens.rules.*` can fail. Unresolved claims and conflicts go to
review, with word claims tolerated. A shipped policy can change those defaults.
Use `groundlens policy show my_policy.yaml --resolved` to inspect the effective settings.
<!-- policy:end -->

## Policy

The checks produce evidence. The policy decides what that evidence means for you: what fails, what goes to a person, and what PASS allows. It is a short YAML file that you own and version with your code. The same answer under two policies can get two different decisions, and both are correct; that difference is your risk appetite, written down.

Four policies ship with GroundLens:

| Policy | For |
|---|---|
| `groundlens_default_v1` (default) | any application. A contradicted figure or a figure from outside the scope fails; an answer of the wrong kind or unit goes to review. No model decides. |
| `groundlens_calculations_v1` | [Verify a single amount or elapsed interval](https://github.com/groundlens-dev/groundlens/blob/main/docs/guides/calculations.md) against explicit operands. |
| `groundlens_fields_v1` | JSON records. Check named fields, dates and opening hours. Send gaps in record coverage to review. |
| `eu_ai_act_high_risk_v1` | systems under Annex III of the EU AI Act. The same rules, with each decision mapped to Art. 15(1) accuracy, Art. 14(4)(a) human oversight and Art. 12(1) record keeping. |

### Write your own policy

Save this example as `credit_desk.yaml`. It extends a shipped policy and overrides only the settings shown.

```yaml
id: credit_desk
version: 1.2.0
extends: eu_ai_act_high_risk_v1
pass_means: "may be shown to the analyst as a summary of the filing"
locale: es-ES                     # how the documents write numbers: 1.234,56
rounding: half_even               # how a recomputed figure may round
scope:
  required: [entity]              # every request must name the borrower
  missing_scope: REVIEW           # or FAIL; never PASS
risk_classes:
  default: credit_information
  mandatory_review: [credit_limit_change]   # always seen by a person
```

```python
import groundlens as gl

verifier = gl.Verifier("credit_desk.yaml", sink=gl.sinks.jsonl("credit-records/"))
record = verifier.check(
    answer="Revenue was 120 EUR.",
    passages=[("ledger", "Revenue was 120 EUR.", {"entity": "Talleres Norte"})],
    scope={"entity": "Talleres Norte"},
    risk_class="credit_limit_change",
)
print(record.decision)  # REVIEW
```

See [Policy YAML](#policy-yaml) for all top-level keys. Unknown keys are errors, not ignored: a misspelt rule never silently does nothing.

### Failure is not a PASS

| Situation | Decision |
|---|---|
| a figure contradicts the passages, under the rounding rule | FAIL |
| a figure comes only from a passage outside the scope | FAIL |
| a required scope key is missing | REVIEW (or FAIL, if the policy says so) |
| a risk class that requires review | At least REVIEW. An explicit FAIL takes precedence. |
| a check could not run, or the judge timed out or failed | REVIEW |
| the record cannot be stored | an exception, and no decision |

The final decision is the worst outcome of all checks.

### Check your policy

```bash
groundlens policy lint credit_desk.yaml                # errors before you deploy
groundlens policy show --resolved credit_desk.yaml     # every default filled in
```

The hash of the resolved policy goes into every record it decides, so each decision can be traced to the exact rules that produced it.

Measure the effects of a policy change before rolling it out.

- `groundlens measure` estimates the share of wrong answers among those that passed, from a small sample your team labels without seeing the verdicts, with a 95 % confidence interval, per risk class, and the cost per decision.
- `groundlens replay` runs past traffic under the new policy and lists the decisions that would change.

Both reports are signed. Full reference: [Writing policies](https://groundlens.readthedocs.io/en/latest/guides/writing-policies.html).

<br>

## Security

GroundLens sits on the path between a model and a decision, and its records are meant to be evidence. Both make it a target: an attacker may try to get a wrong answer through, or to alter the trail afterwards.

| Threat | Control |
|---|---|
| A wrong answer passes | Inspect evidence for every material claim. A PASS can lack support. With a configured sink, a storage failure stops `check()`. |
| Instructions hidden in passages steer the judge | Passages are delimited data in a fixed, versioned template; the judge can only escalate; adversarial tests |
| A record is edited or an interior chain link is removed or reordered | SHA-256 content hash, hash chain, signature; `groundlens record verify` checks offline with the public key alone |
| The signing key leaks | Use an external signer to keep private keys in AWS KMS, Azure Key Vault or a PKCS#11 HSM. Local signing uses an in-process key. |
| Two writers fork a chain | Conditional writes in every sink; a lost race is retried, never overwritten |
| Data leaves through the verifier | The Rust engine runs offline. Optional integrations can send data to services you configure. |
| Hostile input exhausts the parser | Bounded numeral grammar against regular-expression DoS; fuzz tests for selected parsers |
| A tampered release | Pinned and hashed CI dependencies, SLSA Build Level 3 provenance, signed release binaries, OpenSSF Scorecard |

Report vulnerabilities privately through [GitHub security advisories](https://github.com/groundlens-dev/groundlens/security/advisories/new). See [SECURITY.md](https://github.com/groundlens-dev/groundlens/blob/main/SECURITY.md).

<br>

## Contributing

If GroundLens got one of your answers wrong, that case is the most valuable contribution there is. Checks, connectors and documentation are welcome too; [CONTRIBUTING.md](https://github.com/groundlens-dev/groundlens/blob/main/CONTRIBUTING.md) explains how to start.

<br>

## Open source

Apache-2.0, all of it: engine, checks, policies, connectors, command line and MCP server. Verification evidence has to be checkable by anyone, without our software or our permission, and that only holds if the verifier is open. 

<br>

## Contact

You can contact the developer at javier@groundlens.dev

<br>

<div align="center">

<sub>Copyright GroundLens 2026</sub>

</div>
