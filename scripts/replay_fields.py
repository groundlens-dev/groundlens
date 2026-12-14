# SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
# SPDX-License-Identifier: Apache-2.0
"""Replay archived RAGTruth inputs locally. No provider calls."""
import argparse
import csv
import hashlib
import json
import subprocess
import zipfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CHANNELS = {"groundlens.datetime", "groundlens.structured"}


def replay(data, binary, output):
    local, jev = {}, {}
    if (data / "pilot.zip").exists():
        with zipfile.ZipFile(data / "pilot.zip") as archive:
            for name, digest in json.loads(archive.read("manifest.json"))["inputs"].items():
                if name not in ("response.jsonl", "source_info.jsonl"):
                    raise ValueError(name)
                if hashlib.sha256((data / name).read_bytes()).hexdigest() != digest:
                    raise ValueError(f"Dataset hash mismatch for {name}")
            local = json.loads(archive.read("local.json"))
            jev = json.loads(archive.read("jev.json"))
    with (data / "source_info.jsonl").open(encoding="utf-8") as f:
        sources = {x["source_id"]: x for x in map(json.loads, f)}
    with (data / "response.jsonl").open(encoding="utf-8") as f:
        answers = {x["id"]: x for x in map(json.loads, f) if x["split"] == "test"}
    policy = "groundlens_fields_v1"
    keys = sorted(local or answers)
    requests = []
    for key in keys:
        answer = answers[key]
        source = sources[answer["source_id"]]
        d = source["source_info"]
        task = source["task_type"]
        text = d["passages"] if task == "QA" else d if task == "Summary" else json.dumps(d, ensure_ascii=False)
        requests.append(json.dumps(dict(answer=answer["response"], policy_yaml=policy,
                                        question=d["question"] if task == "QA" else None,
                                        sources=[dict(id="ctx-0", text=text, provenance={})])))
    run = subprocess.run([binary], input="\n".join(requests), text=True, capture_output=True, check=True)
    rows = []
    for key, record in zip(keys, map(json.loads, run.stdout.splitlines()), strict=True):
        hits = [e for e in record["graph"]["evidence"]
                if e["verifier_id"] in CHANNELS and e["result"] == "contradicted"]
        answer = answers[key]
        text = answer["response"]
        overlap = False
        for hit in hits:
            fragment = hit["rationale"].split(" [/")[0]
            if text.count(fragment) == 1:
                start = text.index(fragment)
                overlap |= any(x["start"] < start + len(fragment) and x["end"] > start for x in answer["labels"])
        rows.append(dict(id=key, source_id=answer["source_id"], task=sources[answer["source_id"]]["task_type"],
                         annotated=bool(answer["labels"]), original=local.get(key, {}).get("decision", ""),
                         fields=record["outcome"]["decision"], jev=jev.get(key, {}).get("decision", ""),
                         hold=bool(hits), overlap=overlap,
                         findings=json.dumps([e["rationale"] for e in hits], ensure_ascii=False)))
    with output.open("w", encoding="utf-8", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=rows[0])
        writer.writeheader()
        writer.writerows(rows)
    print("By task, annotation and policy decision:", Counter(
        (r["task"], r["annotated"], r["fields"]) for r in rows))
    for group in (rows, [r for r in rows if r["jev"]]):
        if not group:
            continue
        held = [r for r in group if r["hold"]]
        print(len(group), "answers,", len(held), "held,", sum(r["annotated"] for r in held),
              "annotated,", sum(r["overlap"] for r in held), "localized,", Counter(r["jev"] for r in held))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/debug/examples/replay_fields")
    args = parser.parse_args()
    replay(args.data, args.binary, args.output)
