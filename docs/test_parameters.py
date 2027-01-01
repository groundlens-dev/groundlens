# SPDX-FileCopyrightText: 2027 Javier Marín <javier@jmarin.info>
# SPDX-License-Identifier: Apache-2.0
"""Check the shared README / Sphinx tables without loading the Rust extension."""

import ast
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = ROOT / "python/groundlens"


def signature(path, owner, name):
    """Read declared arguments, including keyword-only arguments and defaults."""
    node = ast.parse(path.read_text(encoding="utf-8"))
    if owner:
        node = next(
            n for n in node.body if isinstance(n, ast.ClassDef) and n.name == owner
        )
    args = next(
        n.args for n in node.body if isinstance(n, ast.FunctionDef) and n.name == name
    )
    if args.vararg or args.kwarg:
        raise ValueError(f"Update the parameter reference for variadic {name}")
    positional = args.posonlyargs + args.args
    defaults = [None] * (len(positional) - len(args.defaults)) + args.defaults
    rows = {}
    for arg, default in zip(
        positional + args.kwonlyargs, defaults + args.kw_defaults, strict=True
    ):
        if arg.arg != "self":
            annotation = ast.unparse(arg.annotation).replace(" | ", " or ")
            rows[arg.arg] = (
                annotation,
                "required" if default is None else ast.unparse(default),
            )
    return rows


class ParameterTables(unittest.TestCase):
    maxDiff = None

    def rows(self, section):
        text = (ROOT / "README.md").read_text(encoding="utf-8")
        block = text.split(f"<!-- {section}:start -->")[1].split(
            f"<!-- {section}:end -->"
        )[0]
        lines = [line for line in block.splitlines() if line.startswith("|")]
        self.assertEqual(lines[0], "| Parameter | Type | Default | Description |")
        rows = {}
        for line in lines[2:]:
            name, kind, default, description = [
                cell.strip().strip("`") for cell in line.strip("|").split("|")
            ]
            self.assertTrue(description, name)
            self.assertNotIn(name, rows)
            rows[name] = (kind, default)
        return rows

    def test_python_parameters(self):
        for section, module, owner, method in [
            ("verifier", "verifier.py", "Verifier", "__init__"),
            ("check", "verifier.py", "Verifier", "check"),
            ("verify", "verify.py", None, "verify"),
        ]:
            with self.subTest(section=section):
                self.assertEqual(
                    self.rows(section), signature(PACKAGE / module, owner, method)
                )

    def test_policy_keys(self):
        source = (ROOT / "crates/gl-policy/src/lib.rs").read_text(encoding="utf-8")
        body = source.split("pub struct Policy {", 1)[1].split("\n}", 1)[0]
        self.assertEqual(
            set(self.rows("policy")), set(re.findall(r"^\s*pub (\w+):", body, re.M))
        )


if __name__ == "__main__":
    unittest.main()
