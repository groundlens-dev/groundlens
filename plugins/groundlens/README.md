# GroundLens for Claude Code, Codex and OpenClaw

Check a draft against documents or JSON records before acting on it.

- **PASS** means the policy allows the draft. Confirm the required claims have support.
- **FAIL** identifies a conflict. Correct it from the source and verify again.
- **REVIEW** calls for more evidence or a reviewer. Keep unresolved claims explicit.

The deterministic checks run locally without a model.

## What is inside

- **The skill** `groundlens`: tells the assistant when to check (answers with figures, dates,
  amounts or names taken from documents) and what to do with each result.
- **The MCP server** `groundlens`: read-only tools. `verify_answer` checks an
  answer against its sources; `verify_run` checks an agent's tool calls against a policy;
  `verify_records` checks a log of signed records. Servers running 7.1 or later also
  expose `verify_batch` for several drafts and `validate_policy` for answer policies.

## Install

You need [uv](https://docs.astral.sh/uv/) (it runs the server with `uvx`).

**Claude Code**

```bash
claude plugin marketplace add groundlens-dev/groundlens
claude plugin install groundlens@groundlens
```

**Codex**

```bash
codex mcp add groundlens -- uvx --from "groundlens[mcp]" groundlens mcp
```

**OpenClaw**

```bash
clawhub install groundlens
```

## GroundLens 7 and later

For JSON sources, call `verify_answer` with `policy="groundlens_fields_v1"`.
A ticket can support its status while leaving payment authorization unresolved.
Inspect `evidence` for each material claim. `has_support` means at least one claim
has support. Plain text does not activate field checks.

Check the server version before using this policy. The Claude plugin pins
its server to a published release. If the running server is older than 7,
upgrade it before requesting field checks. See the [skill](skills/groundlens/SKILL.md)
for a complete example and CLI exit codes.

## Privacy

Everything runs on your machine.

- **What it collects:** nothing. The MCP server reads the answer and the sources your
  assistant passes to it in a call, and returns a result.
- **Use and storage:** the text is used only to compute that result. Nothing is written to
  disk unless you pass a log path yourself.
- **Sharing:** none. No telemetry, no analytics, no network calls. The only download is the
  `groundlens` package and its dependencies from PyPI when `uvx` first starts the server;
  the manifest pins GroundLens. The repository lockfile records a resolved dependency set.
- **Retention:** none. Nothing is kept after the call returns.
- **Contact:** javier@groundlens.dev

## More

- Try it in the browser: <https://huggingface.co/spaces/groundlens/groundlens>
- Code and benchmark: <https://github.com/groundlens-dev/groundlens>
- Custom setups and calibration audits: <https://groundlens.dev>

Apache-2.0.
