# Python API

This reference describes the package version used to build these docs.
Check `groundlens.__version__` in your own environment. The two functions
`verify_batch` and `validate_policy` require 7.1.0 or later.

```{contents}
:local:
:depth: 1
```

## Verifying

For a compact comparison see [Parameter tables](#parameter-tables).

Use `verify` to return a signed record for one answer or `Verifier.check`
to require storage through a configured sink. For
[batch verification](../getting-started/quickstart.md#check-several-answers-in-python)
pass 1–32 mappings with `answer` and `sources`. Each may include `question`,
`locale`, `scope` and `risk_class`. Supply `policy` once for the batch.
Unlike the MCP response, the Python result is a list of independent
`Record` objects. For policy inputs and error handling see
[policy validation](../guides/writing-policies.md#validate-before-use).

```{eval-rst}
.. autoclass:: groundlens.Verifier
   :members: check, seal, store, judge_prompt

.. autofunction:: groundlens.verify
.. autofunction:: groundlens.verify_batch
.. autofunction:: groundlens.validate_policy
.. autofunction:: groundlens.verify_run
```

## Parameter tables

```{include} ../../README.md
:start-after: <!-- python-parameters:start -->
:end-before: <!-- python-parameters:end -->
```

## Records

```{eval-rst}
.. autoclass:: groundlens.Record
   :members:
   :show-inheritance:

.. autoclass:: groundlens.RunRecord
   :members:
   :show-inheritance:
```

## Evidence

```{eval-rst}
.. autoclass:: groundlens.Evidence
   :members:
```

## Judges

```{eval-rst}
.. automodule:: groundlens.judges
   :members: openai_compatible, azure_openai, bedrock, Judge
```

## Measurement and replay

```{eval-rst}
.. automodule:: groundlens.measure
   :members: sample, read_labels, measure, replay, sign, verify_signed
```

## Signers

```{eval-rst}
.. automodule:: groundlens.signers
   :members: local_key, aws_kms, azure_key_vault, pkcs11, Signer
```

## Sinks

```{eval-rst}
.. automodule:: groundlens.sinks
   :members: jsonl, s3_object_lock, azure_blob, postgres, Sink, StoreError, ChainConflict
```

## Policies

```{eval-rst}
.. autoclass:: groundlens.Policy
   :members:
```

## Constants

```{py:data} groundlens.ENGINE_VERSION
The version string of the compiled GLV engine, read from the extension at
import time. Recorded in every evidence record as ``engine_version``.
```

```{py:data} groundlens.__version__
The version of the ``groundlens`` Python package.
```
