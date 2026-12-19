# Security policy

## Supported versions

| Version | Supported |
|---|---|
| [Latest stable release](https://github.com/groundlens-dev/groundlens/releases/latest) | Yes |
| Earlier 7.x releases superseded by a newer stable release | No. Upgrade to the latest stable release. |
| superseded 6.x, 5.x and 4.x | no: upgrade to the latest release; records they wrote stay verifiable |
| 3.x | no: it is the previous Python implementation, kept at tag `v3.1.0` for reproducibility |
| 2.x and earlier | no, and its published figures were withdrawn |

The version on `main` can be ahead of the published package. Check
`groundlens --version` in your deployment and compare it with
[PyPI](https://pypi.org/project/groundlens/). A plugin may pin its own
[server version](plugins/groundlens/.mcp.json). Record compatibility and
security support are separate. See [record verification](docs/concepts/records.md).

## Reporting a vulnerability

Report privately through GitHub Security Advisories:

**https://github.com/groundlens-dev/groundlens/security/advisories/new**

Please do not open a public issue for anything exploitable.

**What to expect.** Acknowledgement within 7 days. An assessment with a fix or a
rejection within 30 days. If a fix ships, you are credited in the advisory unless
you ask otherwise. If we disagree that a report is a vulnerability, you get the
reasoning in writing and you are free to disclose.

**Disclosure.** Coordinated. We ask for 90 days from acknowledgement, or until a
fix is released, whichever comes first.

## What this software touches

GroundLens reads untrusted text by definition: model output and retrieved
documents both. Three consequences shape the code.

**No network access in the engine, ever.** The Rust engine performs verification
locally. The base Python wheel has no mandatory Python dependencies.
CI checks the Rust dependency graph for prohibited network libraries.

Everything that talks to another system does it through a client you create
and pass in: the judge (your OpenAI, Azure or Bedrock client), the signers
(your KMS, Key Vault or PKCS#11 session), the sinks (your S3, Blob or
database connection) and the observability connectors (your OpenTelemetry
providers or Langfuse client). GroundLens holds no credentials and opens no
connection you did not configure. What the judge sees is exactly the prompt
`groundlens judge show-template` prints; text in a passage is data inside
that prompt, never an instruction, and adversarial tests check it.

**Regular-expression denial of service is a real risk here.** The numeral
grammar bounds digit-group repetition instead of using an unbounded `+`,
which would backtrack quadratically on adversarial input. Tests keep that
bound, and cargo-fuzz targets under `fuzz/` exercise the numeral, quantity,
normalisation and policy parsers.

**Record integrity.** Each signed answer record carries a content hash
and a signature. A chained record also references its predecessor.
Use `groundlens record verify` or `glv record verify` for answer logs.
Each `verify_batch` result is independently signed. Verify those records
individually and compare signer identities against trusted keys when
attribution matters. Evidence may include source text. Protect records
according to the sensitivity of the underlying material.

## Out of scope

- Vulnerabilities in the clients you pass in (model, key, storage and
  observability SDKs). Report those to their vendors.
- Vulnerabilities in build-time dependencies. Report those upstream; we will
  pick up the fix. See the [Dependabot configuration](.github/dependabot.yml) and [Scorecard workflow](.github/workflows/scorecard.yml).
- Anything in versions before 3.0.0. That tree is retracted, not maintained.
