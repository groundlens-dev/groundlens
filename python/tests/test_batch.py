# SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
# SPDX-License-Identifier: Apache-2.0

import asyncio
import json

import pytest

from groundlens import Policy, Record, validate_policy, verify_batch
from groundlens.mcp import tools

ITEMS = [
    {"answer": "Total 120 EUR", "sources": [["invoice", "Total 120 EUR"]]},
    {"answer": "Total 120 EUR", "sources": [{"id": "b", "text": "Total 150 EUR"}]},
    {"answer": "Total 120 EUR", "sources": ["No amount given"]},
]


def test_results_in_order_with_isolated_sources_and_valid_signatures():
    records = verify_batch(ITEMS)
    assert [r.decision for r in records] == ["PASS", "FAIL", "REVIEW"]
    result = tools.verify_batch(ITEMS)
    assert result["counts"] == {"PASS": 1, "FAIL": 1, "REVIEW": 1}
    for item, original, row in zip(ITEMS, records, result["results"], strict=True):
        Record.from_json(json.dumps(row["record"])).verify()
        assert row["content_hash"] == original.content_hash == tools.verify_answer(**item)["content_hash"]


def test_policy_is_shared_and_scope_is_per_item():
    source = {"id": "a", "text": "Revenue 120 EUR", "provenance": {"entity": "A"}}
    records = verify_batch([{"answer": "Revenue 120 EUR", "sources": [source], "scope": {"entity": entity}}
                            for entity in ("A", "B")], policy=Policy.default())
    assert [r.decision for r in records] == ["PASS", "FAIL"]
    assert records[0].policy_hash == records[1].policy_hash == Policy.default().hash


@pytest.mark.parametrize("bad", [
    {"sources": []}, {"sources": "120 EUR"}, {"sources": [None]}, {"answer": " "},
    {"sources": [["a", "120 EUR", "invalid"]]}, {"sources": [{"text": 12}]},
    {"policy": "groundlens_default_v1"}, {"log": "out.log"}, {"scope": []},
])
def test_bad_input_never_becomes_a_decision(bad):
    with pytest.raises(ValueError, match=r"items\[1\]"):
        verify_batch([ITEMS[0], {**ITEMS[1], **bad}])


def test_batch_limits():
    for invalid in [[], ITEMS[:1] * 33]:
        with pytest.raises(ValueError, match="32"):
            verify_batch(invalid)
    assert len(verify_batch(ITEMS[:1] * 32)) == 32


def test_validate_policy_resolves_identity_and_lints_without_reading_paths(tmp_path):
    p = Policy.default()
    for text in [p.id, p.yaml]:
        assert validate_policy(text) == {"valid": True, "policy_id": p.id, "version": p.version,
                                         "policy_hash": p.hash, "errors": []}
    custom = "id: audit_v1\nversion: 1.0.0\nextends: groundlens_default_v1"
    result = validate_policy(custom)
    assert result["valid"] and result["policy_id"] == "audit_v1"
    assert result["policy_hash"] == verify_batch(ITEMS[:1], policy=custom)[0].policy_hash
    path = tmp_path / "policy.yaml"
    path.write_text(p.yaml, encoding="utf-8")
    for bad in ["", "not_a_policy", str(path), "bad: [", custom + "\nextra: invalid",
                "id: broken\nversion: 1\nverifiers:\n  required: [missing]"]:
        result = validate_policy(bad)
        assert not result["valid"] and result["errors"] and result["policy_hash"] is None
        with pytest.raises(ValueError):
            verify_batch(ITEMS, policy=bad)


def test_registered_batch_and_policy_tools():
    pytest.importorskip("mcp")
    from groundlens.mcp.server import build_server

    async def exercise():
        server = build_server()
        registered = {t.name: t for t in await server.list_tools()}
        assert {"verify_answer", "verify_batch", "verify_run", "verify_records", "validate_policy"} <= registered.keys()
        for tool in registered.values():
            assert tool.output_schema["properties"]
            assert all(p.get("description") for p in tool.input_schema["properties"].values())
        field = registered["verify_batch"].input_schema["properties"]["items"]
        assert field["minItems"] == 1 and field["maxItems"] == 32
        policy = await server.call_tool("validate_policy", {"policy": "groundlens_default_v1"})
        assert policy.structured_content["valid"]
        bad = await server.call_tool("validate_policy", {"policy": "unknown_id"})
        assert bad.structured_content["errors"] and not bad.structured_content["valid"]
        batch = await server.call_tool("verify_batch", {"items": ITEMS})
        assert batch.structured_content["counts"] == {"PASS": 1, "FAIL": 1, "REVIEW": 1}
        assert batch.structured_content["results"][0]["policy_hash"] == policy.structured_content["policy_hash"]

    asyncio.run(exercise())
