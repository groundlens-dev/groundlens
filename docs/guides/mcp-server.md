# MCP server

An agent or [Model Context Protocol](https://modelcontextprotocol.io) client
can check drafts individually or in batches, validate an answer policy,
evaluate a raw execution trace or inspect an existing signed log.
The server runs over stdio.

This is the other side of the [runtime](../concepts/runtime.md): the runtime
*observes* an MCP session to verify it after the fact; the MCP server *is* a
server an agent calls, so verification becomes a step the agent can take itself.

## Install and run

The server is an optional extra, so the base package keeps its zero
dependencies.

```{code-block} bash
python -m pip install --upgrade "groundlens[mcp]"
groundlens-mcp            # runs the server over stdio
```

`python -m groundlens.mcp` runs the same server.

The five tools below require a 7.1.0 server. If only three appear, check the
server version in the client, including any plugin pin, and restart it after
upgrading. A hosted inspector may be running a different build.

## The tools

```{list-table}
:header-rows: 1

* - Tool
  - What it does
* - `verify_answer`
  - Verify an answer against its sources under a policy. Returns the decision
    (`PASS` / `REVIEW` / `FAIL`), the evidence, the regulatory mapping and the
    signed record. Sources are `(id, text)` or `(id, text, provenance)`
    tuples, `{"id","text","provenance"}` dicts, or bare strings. Pass `scope`
    (`{"entity": "UPS"}`) to turn on the scope check, and `risk_class` when the
    policy defines risk classes.
* - `verify_batch`
  - Check 1–32 drafts under one answer policy. Returns counts and ordered signed results.
* - `validate_policy`
  - Resolve and lint an answer policy. Returns its identity and hash or validation errors.
* - `verify_run`
  - Gate an MCP execution trace under an execution policy. Returns the gate
    (`ALLOW` / `REVIEW` / `DENY`), any breaches, and the signed run record.
* - `verify_records`
  - Check signatures, hashes and chain links offline. Supply a JSON Lines log
    containing signed answer records or signed run records. Use `verify_run`
    for raw JSON-RPC messages.
```

## Validate a policy and verify a batch

Call `validate_policy` with `{"policy":"groundlens_default_v1"}`. The policy can
also be inline YAML. Check `valid` before using it. Resolve any entries in
`errors` and compare the returned `policy_hash` with the hash in each result.
This check concerns the policy definition. It cannot establish whether the
policy is appropriate for a particular business decision.

Use these arguments for `verify_batch` in the MCP Inspector.

```json
{
  "policy": "groundlens_default_v1",
  "items": [
    {"answer": "Total 120 EUR", "sources": ["Total 120 EUR"]},
    {"answer": "Total 120 EUR", "sources": ["Total 150 EUR"]},
    {"answer": "Total 120 EUR", "sources": ["No amount given"]}
  ]
}
```

Expect one PASS, one FAIL and one REVIEW, in that order. Each item takes
its own sources and optional question, locale, scope and risk_class. The
result contains `counts` and an ordered `results` array with the same fields
as `verify_answer`. Each record is independently signed. Do not treat
separate signatures as a hash chain. Invalid inputs stop the call without
returning partial decisions. Neither new tool reads policy files from disk.
A valid request can still return REVIEW or FAIL. Treat call errors separately.

Each item requires `answer` and `sources`. A batch can share one policy,
but cannot override it per item. For calculations, supply
`policy="groundlens_calculations_v1"` and [one source per item](calculations.md).

In Python, `verify_batch(items, policy=...)` returns a list of Record objects.
Pass a built-in ID, inline YAML or a preloaded Policy object. The Python
`validate_policy(text)` function returns the same dictionary as its MCP tool.

## Connecting a client

An MCP client launches the server as a subprocess and talks to it over stdio.
Cursor uses `mcpServers` in `.cursor/mcp.json`. Merge the following entry into the existing configuration.

```{code-block} json
{
  "mcpServers": {
    "groundlens": {
      "command": "groundlens-mcp"
    }
  }
}
```

VS Code uses `servers` in `.vscode/mcp.json`.

```{code-block} json
{
  "servers": {
    "groundlens": {
      "type": "stdio",
      "command": "groundlens-mcp"
    }
  }
}
```

If the command is not on the client's `PATH`, use the interpreter form:

```{code-block} json
{
  "mcpServers": {
    "groundlens": {
      "command": "python",
      "args": ["-m", "groundlens.mcp"]
    }
  }
}
```

For Cursor and other clients using `mcpServers`, [uv](https://docs.astral.sh/uv/) can install the package on first use.

```{code-block} json
{
  "mcpServers": {
    "groundlens": {
      "command": "uvx",
      "args": ["--from", "groundlens[mcp]", "groundlens", "mcp"]
    }
  }
}
```

Keep `--from "groundlens[mcp]"`. Without it, `uvx groundlens-mcp` installs
`groundlens-mcp`, an old package that only says where the server moved.

Once connected, the client lists the five tools and can call them. For example,
an agent can call `verify_answer` on its own draft before returning it, and act
on a `FAIL`.

## Verify a JSON record

With a 7.x server, call `verify_answer` with these arguments.

```{code-block} json
{
  "answer": "Status: Open and payment has been authorized.",
  "sources": [{"id": "ticket", "text": "{\"status\":\"Open\"}"}],
  "policy": "groundlens_fields_v1"
}
```

Expect REVIEW and `has_support=true`. Inspect the individual `evidence` items.
The status matches `/status`. Payment authorization needs additional evidence.
Each item includes its `rationale`. A PASS may have `has_support=false`, for
example if no field verifier applied. A tool error is separate from all three
decisions. Use the signed `record` for offline verification.

## What runs where

The local server uses the same engine as Python. Identical normalized requests
with the same engine version and policy produce the same deterministic content
hash. Use explicit source IDs across clients, since generated IDs can differ.
Record IDs, timestamps and signatures can differ between calls.
Local verification requires no model or network connection.
