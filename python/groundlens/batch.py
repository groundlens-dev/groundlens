# SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
# SPDX-License-Identifier: Apache-2.0

"""Independent signed checks under one resolved answer policy."""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from typing import Any

from groundlens.policy import Policy, PolicyError
from groundlens.record import Record
from groundlens.verify import verify

MAX_BATCH = 32


def answer_policy(policy: str | Policy | None) -> Policy:
    """Resolve a built-in ID or inline YAML without probing the server filesystem."""
    if policy is None:
        return Policy.default()
    if isinstance(policy, Policy):
        return policy
    text = policy.strip()
    if not text:
        raise ValueError("Provide a built-in answer policy ID or inline YAML.")
    if "\n" in text or ":" in text or text.startswith("{"):
        return Policy.from_yaml(text)
    return Policy.builtin(text)


def validate_policy(policy: str) -> dict[str, Any]:
    """Parse, resolve and lint an answer policy. Return its identity or actionable errors."""
    try:
        pol = answer_policy(policy)
        # Read identity from the canonical mapping, including for inline JSON.
        resolved = Policy.from_yaml(pol.resolved_yaml)
    except ValueError as exc:
        problems = exc.problems if isinstance(exc, PolicyError) else [str(exc)]
        return {"valid": False, "errors": problems, "policy_id": None, "version": None, "policy_hash": None}
    return {"valid": True, "errors": [], "policy_id": resolved.id, "version": resolved.version,
            "policy_hash": pol.hash}


def _sources(sources: Any) -> list[tuple[str, str, dict[str, str]]]:
    if not isinstance(sources, (list, tuple)) or not sources:
        raise ValueError("sources must be a non-empty list")
    result = []
    for i, source in enumerate(sources):
        sid, provenance = f"source_{i + 1}", {}
        if isinstance(source, str):
            text = source
        elif isinstance(source, Mapping) and set(source) <= {"id", "text", "provenance"}:
            sid, text, provenance = source.get("id", sid), source.get("text"), source.get("provenance", {})
        elif isinstance(source, (list, tuple)) and len(source) in (2, 3):
            sid, text = source[:2]
            if len(source) == 3:
                provenance = source[2]
        else:
            raise ValueError(f"unknown source format at index {i}")
        if not all(isinstance(s, str) and s.strip() for s in (sid, text)):
            raise ValueError(f"source {i} requires non-empty text and ID")
        if not _string_map(provenance):
            raise ValueError(f"source {i} provenance must map strings to strings")
        result.append((sid, text, dict(provenance)))
    return result


def _string_map(value: Any) -> bool:
    return isinstance(value, Mapping) and all(isinstance(k, str) and isinstance(v, str) for k, v in value.items())


def verify_batch(items: Sequence[Mapping[str, Any]], *, policy: str | Policy | None = None) -> list[Record]:
    """Check 1–32 drafts in order. Each item requires answer and sources.

    Optional per-item fields are question, locale, scope and risk_class.
    Each result has its own signature. Invalid input raises without returning a partial batch.
    """
    if not isinstance(items, (list, tuple)) or not 1 <= len(items) <= MAX_BATCH:
        raise ValueError(f"provide 1 to {MAX_BATCH} items")
    pol = answer_policy(policy)
    records = []
    for index, item in enumerate(items):
        try:
            if not isinstance(item, Mapping) or set(item) - {
                "answer", "sources", "question", "locale", "scope", "risk_class"
            }:
                raise ValueError("expected an answer request with no unknown fields")
            answer = item.get("answer")
            if not isinstance(answer, str) or not answer.strip():
                raise ValueError("answer must be a non-empty string")
            if not isinstance(item.get("locale", "und"), str):
                raise ValueError("locale must be a string")
            for key in ("question", "risk_class"):
                if item.get(key) is not None and not isinstance(item[key], str):
                    raise ValueError(f"{key} must be a string")
            if item.get("scope") is not None and not _string_map(item["scope"]):
                raise ValueError("scope must map strings to strings")
            records.append(verify(answer, _sources(item.get("sources")), policy=pol,
                                  question=item.get("question"), locale=item.get("locale", "und"),
                                  scope=item.get("scope"), risk_class=item.get("risk_class")))
        except (ValueError, TypeError) as exc:
            raise ValueError(f"items[{index}]: {exc}") from exc
    return records
