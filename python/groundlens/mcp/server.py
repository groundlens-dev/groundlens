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

from groundlens.batch import MAX_BATCH
from groundlens.mcp import tools

try:
    from mcp.server.mcpserver import MCPServer
    from mcp.types import ToolAnnotations
    from pydantic import BaseModel, ConfigDict, Field, WithJsonSchema
    from typing_extensions import TypedDict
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


class BatchItem(BaseModel):
    """One independent draft and its own evidence."""
    model_config = ConfigDict(extra="forbid")
    answer: str = Field(min_length=1, description="One proposed answer, for example 'Total 120 EUR'.")
    sources: list[_SOURCE] = Field(min_length=1, description="Passages for this draft only, as text, records or ID/text pairs.")
    question: str | None = Field(default=None, description="Original question. Never evidence.")
    locale: str = Field(default="und", description="Number locale such as en or es. The default is unspecified.")
    scope: dict[str, str] | None = Field(default=None, description="Provenance values required in the source.")
    risk_class: str | None = Field(default=None, description="Risk category declared by the shared policy.")


class AnswerResult(TypedDict):
    decision: str
    has_support: bool
    policy_id: str
    policy_hash: str
    content_hash: str
    record_hash: str
    report: str
    regulatory_mapping: list[Any]
    reasons: list[str]
    evidence: list[dict[str, Any]]
    record: dict[str, Any]


class BatchResult(TypedDict):
    counts: dict[str, int]
    results: list[AnswerResult]


class PolicyResult(TypedDict):
    valid: bool
    errors: list[str]
    policy_id: str | None
    version: str | None
    policy_hash: str | None


class RunResult(TypedDict):
    gate: str
    breaches: list[Any]
    run_id: str
    policy_hash: str | None
    record_hash: str
    record: dict[str, Any]


class LogResult(TypedDict):
    ok: bool
    verified: int
    kind: str


def build_server() -> "MCPServer":
    """Build the MCP server with the five verification tools registered."""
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
            "Use verify_batch for independent drafts under one policy. Preflight an answer policy with "
            "validate_policy. verify_records checks signatures offline. verify_run checks execution traces."
        ),
    )

    # The tools only read their arguments and return a result: they write nothing, call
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
    ) -> AnswerResult:
        """Check one draft against its source passages before sending it.

        Example: answer "Total 150 EUR" with sources ["Total 120 EUR"] yields FAIL.
        Returns a signed PASS, REVIEW or FAIL with reasons and per-claim evidence.
        PASS may lack support. Inspect evidence even when has_support is true.
        For several independent drafts under one policy, use verify_batch.
        """
        return tools.verify_answer(
            answer, sources, question=question, locale=locale, policy=policy, scope=scope, risk_class=risk_class
        )

    @server.tool(name="verify_batch", title="Verify multiple answers", annotations=_hints("Verify multiple answers"))
    def verify_batch(
        items: Annotated[list[BatchItem], Field(
            min_length=1, max_length=MAX_BATCH,
            description="One to 32 independent drafts. Each requires answer and its own non-empty sources.",
        )],
        policy: Annotated[str | None, Field(
            description="One built-in answer policy ID or inline YAML for all items. Defaults to groundlens_default_v1."
        )] = None,
    ) -> BatchResult:
        """Check multiple drafts in one call under a common answer policy.

        Example items: [{"answer":"120 EUR","sources":["120 EUR"]}].
        Returns counts and one signed result per item in input order. Inspect each
        result's evidence. Invalid input stops the batch without partial results.
        Use verify_records for an existing signed log.
        """
        return tools.verify_batch([item.model_dump() for item in items], policy)

    @server.tool(name="validate_policy", title="Validate an answer policy", annotations=_hints("Validate an answer policy"))
    def validate_policy(
        policy: Annotated[str, Field(
            description="Built-in answer policy ID such as groundlens_default_v1, or inline YAML. Paths are not read."
        )],
    ) -> PolicyResult:
        """Check an answer policy before using verify_answer or verify_batch.

        Resolves inheritance and checks the schema and verifier references.
        Returns valid, errors, and the resolved ID, version and hash on success.
        Does not check a draft or validate execution policies for verify_run.
        """
        return tools.validate_policy(policy)

    @server.tool(name="verify_run", title="Evaluate an MCP trace", annotations=_hints("Evaluate an MCP trace"))
    def verify_run(
        trace: Annotated[str, Field(description="Raw MCP JSON-RPC messages, one per line, in execution order.")],
        policy: Annotated[str, Field(description="Execution policy as YAML, JSON or a local path.")],
        run_id: Annotated[str, Field(description="Stable identifier for this execution, e.g. run-42.")],
        system: Annotated[str, Field(description="Name of the deployed agent or system.")],
        system_version: Annotated[str | None, Field(description="Deployed system version, if known.")] = None,
        started_at: Annotated[str | None, Field(description="ISO start time. Defaults to the current time.")] = None,
    ) -> RunResult:
        """Evaluate raw agent tool calls against an execution policy.

        Returns ALLOW, REVIEW or DENY, breaches and a newly signed run record.
        For previously signed records use verify_records instead.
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
    def verify_records(
        records: Annotated[str, Field(description="JSON Lines from one signed GroundLens answer or run log, in chain order.")],
    ) -> LogResult:
        """Check the integrity of a previously signed GroundLens log offline.

        Checks hashes, chain links and signatures. Returns ok, verified count and
        log kind. An altered record raises an error. For raw JSON-RPC messages
        use verify_run. This tool does not reassess the original decision.
        """
        return tools.verify_records(records)

    return server


def run() -> None:
    """Run the server over stdio. This is the console-script entry point."""
    build_server().run()
