# SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
# SPDX-License-Identifier: Apache-2.0

import pytest

from groundlens import Record, verify


@pytest.mark.parametrize(
    "answer, decision, support",
    [
        ("Status: Open.", "PASS", True),
        ("Status: Closed.", "FAIL", False),
        ("Status: Open and payment has been authorized.", "REVIEW", True),
        ("Priority: High.", "REVIEW", False),
    ],
)
def test_installed_policy_and_signed_evidence(answer, decision, support):
    result = verify(answer, ['{"status":"Open"}'], policy="groundlens_fields_v1")
    record = Record.from_json(result.to_json())
    record.verify()
    assert record.decision == decision
    assert record.has_support is support
    assert record.policy_id == "groundlens_fields_v1"
    if decision == "FAIL":
        assert "/status" in record.evidence[0].notes


def test_plain_text_pass_does_not_imply_field_support():
    record = verify("Status: Closed.", ["Status: Open."], policy="groundlens_fields_v1")
    assert record.decision == "PASS"
    assert not record.has_support


def test_hours_report_the_exact_field():
    record = verify("Monday 7:00 PM to 10:30 PM", ['{"hours":{"Monday":"7:0-10:30"}}'],
                    policy="groundlens_fields_v1")
    assert record.decision == "FAIL"
    assert any(e.verifier_id == "groundlens.datetime" and "/hours/Monday" in e.notes
               for e in record.evidence)
