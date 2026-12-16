# SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
#
# SPDX-License-Identifier: Apache-2.0

"""The MCP server tools. The tool logic is tested directly; the server
registration is tested when the MCP SDK is installed (the ``[mcp]`` extra)."""

from __future__ import annotations

import json
from pathlib import Path

import pytest

from groundlens import verify
from groundlens.mcp import tools

DENY_SHELL_POLICY = """
id: test_exec_v1
rules:
  - id: no-shell
    match: tool
    name: shell.exec
    effect: DENY
default: ALLOW
"""

TRACE = "\n".join(
    json.dumps(m)
    for m in [
        {"jsonrpc": "2.0", "id": 1, "method": "tools/call",
         "params": {"name": "shell.exec", "arguments": {"cmd": "rm -rf /"}}},
        {"jsonrpc": "2.0", "id": 1, "result": {"isError": True, "content": [{"type": "text", "text": "blocked"}]}},
    ]
)


def test_verify_answer_flags_a_numeric_contradiction():
    out = tools.verify_answer(
        "The invoice total is 1,000 dollars.",
        [("invoice.pdf#p1", "The total amount due is 10,000 dollars.")],
        question="What is the invoice total?",
        locale="en",
    )
    assert out["decision"] == "FAIL"
    assert out["content_hash"].startswith("sha256:")
    assert any(e["verifier_id"] == "groundlens.numeric" and e["result"] == "contradicted" for e in out["evidence"])


def test_verify_answer_accepts_dicts_and_bare_strings():
    out = tools.verify_answer(
        "The total is 10,000 dollars.",
        [{"id": "s1", "text": "The total amount due is 10,000 dollars."}],
        locale="en",
    )
    assert out["decision"] in ("PASS", "REVIEW", "FAIL")
    out2 = tools.verify_answer("The total is 10,000 dollars.", ["The total is 10,000 dollars."], locale="en")
    assert out2["evidence"][0]["source_id"] == "source_1"


def test_verify_execution_denies_a_forbidden_tool():
    out = tools.verify_execution(TRACE, DENY_SHELL_POLICY, run_id="run_test", system="test-agent")
    assert out["gate"] == "DENY"
    assert out["run_id"] == "run_test"
    assert out["record_hash"].startswith("sha256:")


def test_verify_records_round_trip(tmp_path: Path):
    log = tmp_path / "records.jsonl"
    verify("The total is 10,000 dollars.", [("s", "The total amount due is 10,000 dollars.")],
           locale="en", log=log)
    verify("The invoice total is 1,000 dollars.", [("s", "The total amount due is 10,000 dollars.")],
           locale="en", log=log)
    out = tools.verify_records(log.read_text(encoding="utf-8"))
    assert out == {"ok": True, "verified": 2, "kind": "answer"}


def test_verify_records_detects_tampering(tmp_path: Path):
    log = tmp_path / "records.jsonl"
    verify("The invoice total is 1,000 dollars.", [("s", "The total amount due is 10,000 dollars.")],
           locale="en", log=log)
    lines = log.read_text(encoding="utf-8").splitlines()
    tampered = json.loads(lines[0])
    tampered["content"]["outcome"]["decision"] = "PASS"
    with pytest.raises(Exception):
        tools.verify_records(json.dumps(tampered))


def test_verify_records_empty_is_ok():
    assert tools.verify_records("") == {"ok": True, "verified": 0, "kind": "answer"}


def test_server_registers_the_three_tools():
    mcp = pytest.importorskip("mcp")  # noqa: F841 - only run with the [mcp] extra
    import asyncio

    from groundlens.mcp.server import build_server

    server = build_server()
    names = {t.name for t in asyncio.run(server.list_tools())}
    assert {"verify_answer", "verify_run", "verify_records"} <= names


def test_every_tool_says_it_only_reads():
    """Clients and directories (Claude's among them) ask for a title and a read-only hint."""
    pytest.importorskip("mcp")
    import asyncio

    from groundlens.mcp.server import build_server

    for tool in asyncio.run(build_server().list_tools()):
        assert tool.title, tool.name
        assert tool.annotations is not None, tool.name
        assert tool.annotations.title == tool.title
        assert tool.annotations.read_only_hint is True
        assert tool.annotations.destructive_hint is False


def test_verify_answer_checks_the_scope_from_provenance():
    sources = [
        {"id": "ups#p1", "text": "UPS revenue was $91.0 billion.", "provenance": {"entity": "UPS"}},
        ["fdx#p1", "FedEx revenue was $87.7 billion.", {"entity": "FDX"}],
    ]
    out = tools.verify_answer("UPS revenue was $87.7 billion.", sources, locale="en", scope={"entity": "UPS"})
    assert out["decision"] == "FAIL"
    assert any("outside the request scope" in r for r in out["reasons"])
    ok = tools.verify_answer("UPS revenue was $91.0 billion.", sources, locale="en", scope={"entity": "UPS"})
    assert ok["decision"] == "PASS"


def test_the_server_tells_an_agent_what_it_is_for():
    pytest.importorskip("mcp")
    import groundlens
    from groundlens.mcp.server import build_server

    server = build_server()
    assert server.version == groundlens.__version__
    assert "guardrails for LLM answers" in server.instructions
    assert "verify_answer" in server.instructions


def test_the_registry_entry_runs_the_mcp_subcommand_of_this_version():
    import json
    import subprocess
    import sys
    from pathlib import Path

    import groundlens

    entry = json.loads((Path(__file__).resolve().parents[2] / "server.json").read_text())
    package = entry["packages"][0]
    assert entry["version"] == package["version"] == groundlens.__version__
    assert package["runtimeArguments"][0]["value"] == "groundlens[mcp]"
    assert [a["value"] for a in package["packageArguments"]] == ["mcp"]
    help_text = subprocess.run([sys.executable, "-m", "groundlens.cli", "--help"], capture_output=True, text=True).stdout
    assert "mcp" in help_text


def test_mcp_skill_reports_partial_support_and_preserves_signature():
    from groundlens import Record

    path = Path(__file__).resolve().parents[2] / "plugins/groundlens/skills/groundlens/SKILL.md"
    request = json.loads(path.read_text(encoding="utf-8").split("```json")[1].split("```")[0])
    result = tools.verify_answer(**request)
    assert result["decision"] == "REVIEW" and result["has_support"] is True
    assert any("/status" in e["rationale"] for e in result["evidence"] if e["result"] == "supported")
    assert any("unverified_text" in e["notes"] for e in result["evidence"])
    Record.from_json(json.dumps(result["record"])).verify()
    unchecked = tools.verify_answer("Status: Closed.", ["Status: Open."], policy=request["policy"])
    assert unchecked["decision"] == "PASS" and unchecked["has_support"] is False


def test_editor_install_links_start_the_same_mcp_server():
    import base64
    import html
    import re
    from urllib.parse import parse_qs, urlparse

    readme = (Path(__file__).resolve().parents[2] / "README.md").read_text(encoding="utf-8")
    for host in ("cursor.com/en/install-mcp", "vscode.dev/redirect/mcp/install"):
        links = re.findall(r'https://' + re.escape(host) + r'\?[^")]+', readme)
        assert links
        for link in links:
            params = parse_qs(urlparse(html.unescape(link)).query)
            assert params["name"] == ["groundlens"]
            config = params["config"][0]
            if host.startswith("cursor"):
                config = base64.b64decode(config).decode()
            assert json.loads(config) == {"command": "uvx", "args": ["--from", "groundlens[mcp]", "groundlens", "mcp"]}


def test_verify_answer_exposes_editable_source_formats():
    pytest.importorskip("mcp")
    import asyncio

    from groundlens.mcp.server import build_server

    registered = asyncio.run(build_server().list_tools())
    schema = next(tool.input_schema for tool in registered if tool.name == "verify_answer")
    assert set(schema["required"]) == {"answer", "sources"}
    assert all(field.get("description") for field in schema["properties"].values())
    formats = schema["properties"]["sources"]["items"]["anyOf"]
    assert formats[0]["type"] == "string"
    assert {item["type"] for item in formats} == {"string", "object", "array"}


@pytest.mark.parametrize(
    "source",
    [
        "The invoice total is 120 EUR.",
        ["inv", "The invoice total is 120 EUR."],
        ["inv", "The invoice total is 120 EUR.", {"entity": "ACME"}],
        {"id": "inv", "text": "The invoice total is 120 EUR.", "provenance": {"entity": "ACME"}},
    ],
)
def test_invoice_without_question_via_mcp(source):
    pytest.importorskip("mcp")
    import asyncio

    from groundlens.mcp.server import build_server

    async def verify():
        server = build_server()
        for amount, expected in [(150, "FAIL"), (120, "PASS")]:
            args = {"answer": f"The invoice total is {amount} EUR.", "sources": [source]}
            result = await server.call_tool("verify_answer", args)
            assert result.structured_content["decision"] == expected

    asyncio.run(verify())
