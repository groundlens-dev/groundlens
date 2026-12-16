# SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
#
# SPDX-License-Identifier: Apache-2.0

"""The GroundLens MCP server.

Exposes verification as tools an agent (or any MCP client) can call: verify an
answer, verify an execution trace, or verify a log of records offline. It is a
thin layer over the engine and runs over stdio.

The MCP SDK is an optional dependency, installed with ``pip install groundlens[mcp]``.
Importing this module without it raises a clear error.
"""

from __future__ import annotations

from typing import Annotated, Any

from groundlens.mcp import tools

try:
    from mcp.server.mcpserver import MCPServer
    from mcp.types import ToolAnnotations
    from pydantic import Field, WithJsonSchema
except ModuleNotFoundError as e:  # pragma: no cover - exercised only without the extra
    raise ModuleNotFoundError(
        "the GroundLens MCP server needs the MCP SDK. Install it with: pip install 'groundlens[mcp]'"
    ) from e


# Describe the wire formats without changing the existing normalization in
# tools._sources. An empty items schema leaves form clients without an editor.
_PROVENANCE = {"type": "object", "additionalProperties": {"type": "string"}}
_SOURCE = Annotated[
    Any,
    WithJsonSchema(
        {
            "anyOf": [
                {"type": "string", "title": "Passage text"},
                {
                    "type": "object",
                    "title": "Source record",
                    "properties": {
                        "id": {"type": "string"},
                        "text": {"type": "string"},
                        "provenance": _PROVENANCE,
                    },
                    "required": ["text"],
                },
                {
                    "type": "array",
                    "title": "ID and text with optional provenance",
                    "prefixItems": [
                        {"type": "string"},
                        {"type": "string"},
                        _PROVENANCE,
                    ],
                    "minItems": 2,
                    "maxItems": 3,
                },
            ]
        }
    ),
]


def build_server() -> "MCPServer":
    """Build the MCP server with the three verification tools registered."""
    from groundlens import __version__

    server = MCPServer(
        "groundlens",
        title="GroundLens",
        description=(
            "Deterministic verification engine. Checks answers against sources without a "
            "model, decides PASS, REVIEW or FAIL under a policy, and keeps a signed record."
        ),
        version=__version__,
        website_url="https://groundlens.dev",
        instructions=(
            "GroundLens provides deterministic guardrails for LLM answers. Call verify_answer "
            "with the draft and sources. Use the requested policy. For structured checks select "
            "groundlens_fields_v1 and pass one JSON object per source as text for one entity. "
            "Plain text does not activate field checks. PASS means the policy allowed the draft. "
            "Inspect evidence for each material claim. has_support means at least one supported "
            "claim, even on REVIEW or FAIL. On REVIEW request missing evidence or human review. "
            "On FAIL correct the cited discrepancy and recheck. Tool errors are not verdicts. "
            "verify_records checks signatures offline. verify_run checks execution traces."
        ),
    )

    # The three tools only read their arguments and return a result: they write nothing, call
    # no network and give the same output for the same input. Clients and directories read
    # these hints to decide whether to ask the user before a call.
    def _hints(title: str) -> ToolAnnotations:
        return ToolAnnotations(
            title=title,
            read_only_hint=True,
            destructive_hint=False,
            idempotent_hint=True,
            open_world_hint=False,
        )

    @server.tool(name="verify_answer", title="Verify an answer", annotations=_hints("Verify an answer"))
    def verify_answer(
        answer: Annotated[str, Field(description="Draft answer to verify.")],
        sources: Annotated[
            list[_SOURCE],
            Field(
                description="Add one passage per item as text, a source record or an ID and text pair."
            ),
        ],
        question: Annotated[
            str | None,
            Field(description="Original user question. Never counted as evidence."),
        ] = None,
        locale: Annotated[
            str,
            Field(description="Language tag for the input. Leave und for unspecified."),
        ] = "und",
        policy: Annotated[
            str | None,
            Field(
                description="Policy name, path or YAML. Use groundlens_fields_v1 for JSON records."
            ),
        ] = None,
        scope: Annotated[
            dict[str, str] | None,
            Field(description="Required provenance values, such as the entity name."),
        ] = None,
        risk_class: Annotated[
            str | None,
            Field(description="Risk category defined by the selected policy."),
        ] = None,
    ) -> dict[str, Any]:
        """Check an answer against the passages it was written from, before you send it.

        Returns a signed decision, has_support and evidence with reasons. A PASS
        may have no supporting evidence. Inspect individual claims before relying on them.

        sources: (id, text) pairs, {"id","text","provenance"} dicts, or bare strings.
        policy: a built-in name, path or YAML. For JSON records use
            "groundlens_fields_v1". The default checks numeric claims.
        scope: what the request is about, e.g. {"entity": "UPS"}; a figure taken
        from a source whose provenance is another entity fails.
        risk_class: the request's risk class, when the policy defines them.
        Returns the decision (PASS/REVIEW/FAIL), the evidence, the regulatory
        mapping and the record with its content hash.
        """
        return tools.verify_answer(
            answer, sources, question=question, locale=locale, policy=policy, scope=scope, risk_class=risk_class
        )

    @server.tool(name="verify_run", title="Verify an agent run", annotations=_hints("Verify an agent run"))
    def verify_run(
        trace: str,
        policy: str,
        run_id: str,
        system: str,
        system_version: str | None = None,
        started_at: str | None = None,
    ) -> dict[str, Any]:
        """Verify an MCP execution trace under an execution policy and return the run record.

        trace: the MCP session as JSON-RPC messages (JSON Lines).
        policy: the execution policy, as YAML/JSON text or a path.
        Returns the gate (ALLOW/REVIEW/DENY), any breaches, and the signed run record.
        """
        return tools.verify_execution(
            trace,
            policy,
            run_id=run_id,
            system=system,
            system_version=system_version,
            started_at=started_at,
        )

    @server.tool(
        name="verify_records", title="Verify a records log", annotations=_hints("Verify a records log")
    )
    def verify_records(records: str) -> dict[str, Any]:
        """Verify a log of records offline: every hash, every link, every signature.

        records: the JSON Lines text of an answer-record or run-record log.
        Returns {"ok", "verified", "kind"}; fails if any record or link was altered.
        """
        return tools.verify_records(records)

    return server


def run() -> None:
    """Run the server over stdio. This is the console-script entry point."""
    build_server().run()
