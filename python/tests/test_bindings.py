# SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
# SPDX-License-Identifier: Apache-2.0

import json
from pathlib import Path

from groundlens import Record, validate_policy, verify_batch
from groundlens.mcp import tools

EXAMPLES = Path(__file__).resolve().parents[2] / "examples" / "bindings"


def test_bound_calculation_via_python_and_mcp():
    policy = (EXAMPLES / "financial.yaml").read_text()
    info = validate_policy(policy)
    assert info["valid"]
    assert not validate_policy(policy.replace("places: 2", "places: 10"))["valid"]
    source = {"AssetsCurrent20231231": "300", "AssetsCurrent20241231": "310"}
    items = [
        {"answer": f"Current assets changed by {v}% from year-end 2023 to year-end 2024, rounded to two decimals.",
         "sources": [json.dumps(s)]}
        for v, s in [("3.33", source), ("3.34", source), ("3.33", {})]
    ]
    records = verify_batch(items, policy=policy)
    assert [r.decision for r in records] == ["PASS", "FAIL", "REVIEW"]
    result = tools.verify_batch(items, policy=policy)
    for record, row in zip(records, result["results"], strict=True):
        assert record.policy_hash == info["policy_hash"]
        assert row["content_hash"] == record.content_hash
        Record.from_json(json.dumps(row["record"])).verify()


def test_reconciliation_via_python_and_mcp():
    policy = (EXAMPLES / "reconciliation.yaml").read_text()
    assert validate_policy(policy)["valid"]
    source = {
        "issuer": "Example", "year": "2025", "currency": "USD",
        "revenue": 1200, "cost": 500,
        "sales": {"external": 1100, "related": 100},
        "expenses": {"direct": 400, "amortization": 100},
    }
    items = [
        {"answer": f"Gross profit totaled {amount} USD.",
         "sources": [json.dumps(dict(source, revenue=total))]}
        for amount, total in [(700, 1200), (600, 1200), (600, 1100)]
    ]
    records = verify_batch(items, policy=policy)
    assert [r.decision for r in records] == ["PASS", "FAIL", "REVIEW"]
    result = tools.verify_batch(items, policy=policy)
    for record, row in zip(records, result["results"], strict=True):
        assert record.content_hash == row["content_hash"]
        Record.from_json(json.dumps(row["record"])).verify()
