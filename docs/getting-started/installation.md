# Installation

## The package

```{code-block} bash
pip install groundlens
```

The wheel carries the engine as a compiled Rust extension. It has **no runtime
dependencies**, needs **no model** and opens **no network connection**.

Python 3.10 or newer, on Linux, macOS or Windows. Wheels are `abi3`, one per
platform, so a single wheel covers every supported Python on that platform.

Installing gives you the `groundlens` Python package and the `groundlens`
command. The calculation policy, `verify_batch` and `validate_policy` require
GroundLens 7.1.0 or later, including the optional reconciliation and
financial grammar settings. The documentation on the development branch
can be ahead of PyPI. Check the installed version before running the examples.
To upgrade an existing installation, run
`python -m pip install --upgrade groundlens`. For the local [MCP server](../guides/mcp-server.md),
upgrade with `python -m pip install --upgrade "groundlens[mcp]"` and restart
the client. Check the version in the environment the client actually launches.

```{code-block} bash
python -c "import groundlens; print(groundlens.__version__)"
groundlens --version
```

## Checking records without Python

Whoever has to check the records, an auditor or another team, does not need
Python. Each [release](https://github.com/groundlens-dev/groundlens/releases)
has a single `glv` binary for Linux, macOS and Windows that verifies records
and shows the policy a record names, with its hash:

```{code-block} bash
glv record verify records.jsonl
glv policy show eu_ai_act_high_risk_v1 --resolved
```

## From source

The engine is a Rust workspace with Python bindings built by
[maturin](https://www.maturin.rs/). To build the wheel yourself:

```{code-block} bash
git clone https://github.com/groundlens-dev/groundlens
cd groundlens/python
python -m pip install 'maturin>=1.7,<2'
maturin develop --release
```

This compiles the Rust extension and installs `groundlens` into the active
environment.
