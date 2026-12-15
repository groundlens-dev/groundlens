# Contributing to GroundLens

The most useful contribution is a small example where GroundLens made the
wrong decision. You can report one without installing Rust or writing a patch.
Documentation fixes, new checks and connector improvements are welcome too.

Please follow the [Code of Conduct](CODE_OF_CONDUCT.md). For a suspected
vulnerability, use the [private reporting process](SECURITY.md).

## Report a decision you disagree with

[Open a bug report](https://github.com/groundlens-dev/groundlens/issues/new?template=bug_report.md)
with the smallest example you can share. Replace customer data, credentials
and private documents with fictional values that reproduce the behavior.

Include the GroundLens version, policy, question if relevant, answer, and
sources in their original format. A JSON record and a plain sentence can
trigger different checks. Give the observed decision, the decision you
expected and the specific claim that explains the difference.

For example, this is a **working reference case** for the field policy.

```python
from groundlens import verify

record = verify(
    "Status: Open and payment has been authorized.",
    ['{"status":"Open"}'],
    policy="groundlens_fields_v1",
)
record.verify()
assert record.decision == "REVIEW"
assert record.has_support
```

The source supports the status. It says nothing about payment authorization.
A regression that lets this answer pass should include both claims in the report.

For a new feature, describe the decision a user needs to make and give one
example that should pass and one that should fail or go to review.

## Find the right place to change

| Area | Start here |
| --- | --- |
| Claim extraction and checks | [Verifiers](crates/gl-verifiers/src) and [numeric parsing](crates/gl-numeric/src) |
| Decisions and evidence | [Policy engine](crates/gl-policy/src), [policies](policies) and [records](crates/gl-record/src) |
| Python API and integrations | [Python package](python/groundlens), [Rust bindings](crates/gl-python/src) and [tests](python/tests) |
| Guides and examples | [Documentation](docs) and [examples](examples) |

See the [architecture](ARCHITECTURE.md) for component boundaries. Keep the
core deterministic and offline. Keep external clients optional and preserve
the base Python package's zero runtime dependencies.

## Run checks locally

Fork the repository, clone your fork and create a branch from the latest
`main`. Run the following commands from the repository root in a POSIX shell.
Choose the checks that cover your change.

### Rust

Install Rust with rustfmt and Clippy. The [Rust workflow](.github/workflows/rust.yml)
lists the toolchain for formatting and linting. The minimum supported Rust
version is in [Cargo.toml](Cargo.toml).

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

### Python

Use Python 3.10 or later and the Rust toolchain. Python 3.12 is a good
starting point. Build the wheel from this checkout so the tests exercise
your changes. Start with a clean output directory for each Python version.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install --require-hashes -r python/requirements-ci.txt
(cd python && maturin build --release --out ../.venv/wheels)
python -m pip install --force-reinstall --no-deps .venv/wheels/groundlens-*.whl
python -m pytest -q python/tests -p no:cacheprovider
```

Rebuild and reinstall the wheel after changing the package. To run just
the field-policy examples, use `python -m pytest -q python/tests/test_fields.py`.
The [Python workflow](.github/workflows/python.yml) runs live-service
tests separately with their own dependencies and services.

### Documentation

In an activated virtual environment, build the guides with the same dependencies
as the [docs workflow](.github/workflows/docs.yml).

```sh
python -m pip install -r docs/requirements.txt
python -m sphinx -b html --keep-going docs .venv/docs
```

## Submit a pull request

- Keep the change focused. Explain the behavior before and after the change.
- For a verifier fix, add a regression test and a nearby case that should
  keep its original decision. Check both false approvals and extra reviews.
- For changes to signed records, check offline verification and compatibility
  with existing records. See the [verification suite](suite/README.md).
- Update examples and documentation when behavior changes. For benchmark
  claims, identify the dataset, sample size, policy and limitations.
- Follow the SPDX conventions in nearby files. Contributions are licensed
  under [Apache-2.0](LICENSE).
- Open a pull request against `main`. List the checks you ran, their results
  and anything you could not test. Link the issue if there is one.
