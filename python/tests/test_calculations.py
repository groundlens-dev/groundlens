# SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
# SPDX-License-Identifier: Apache-2.0

import json
from pathlib import Path

from groundlens import Policy, Record, verify

POLICY = "groundlens_calculations_v1"


def test_month_candidates_have_individual_signed_evidence():
    decisions = []
    for option in ("8", "9", "10"):
        record = verify(option, ["Estamos en diciembre. En marzo sucedió tal cosa."],
                        policy=POLICY, question="¿Cuánto hace que sucedió tal cosa?")
        restored = Record.from_json(record.to_json())
        restored.verify()
        decisions.append(restored.decision)
        assert "9 months" in restored.evidence[0].rationale
        assert restored.has_support == (option == "9")
    assert decisions == ["FAIL", "PASS", "FAIL"]


def test_single_calculation_is_reproducible():
    path = Path(__file__).resolve().parents[2] / "policies" / (POLICY + ".yaml")
    assert Policy.builtin(POLICY).yaml == path.read_text(encoding="utf-8")
    source = json.dumps({"operation": "subtract", "left": "5829", "right": "5735"})
    first = verify("94", [("ledger", source)], policy=POLICY)
    second = verify("94", [("ledger", source)], policy=Policy.load(path))
    assert first.content_hash == second.content_hash
    assert first.decision == "PASS"
    assert first.evidence[0].source_id == "ledger"
    assert "left - right = 94" in first.evidence[0].rationale
