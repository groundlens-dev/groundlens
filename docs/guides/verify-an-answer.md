# Verify an answer

Check an answer against its sources and keep a signed record. Supported
number formats, language patterns and field names vary by verifier.

## Choose the entry point

| Entry point | Source argument | Where the record goes |
|---|---|---|
| `verify()` | `evidence` | Returns a signed record. Set `log` to append it to JSON Lines. |
| `Verifier.check()` | `passages` | Writes to the configured sink before returning. |
| `verify_batch()` | `sources` on each item | Returns a list of independent signed records. |

Both single-answer calls accept `metadata` for trace IDs and other string
pairs. Use `scope` for facts that must match the source provenance.
On a reusable verifier, set `rules`, `units` and `derive` at construction.
The two numeric relaxations `declared_precision` and `percent_as_fraction`
are available on `verify()` only. See the [parameter tables](../reference/python-api.md#parameter-tables).

## The shape of a call

```{code-block} python
from groundlens import verify

record = verify(
    answer,                       # the model output, a string
    [("doc#p1", source_text)],    # (id, text) pairs; the id is what the record cites
    question="...",               # what the model was asked; never a source
    locale="en",                  # how the documents write numbers
    policy="eu_ai_act_high_risk_v1",
    log="records.jsonl",          # optional: append the signed record
)
```

`record.decision` is `PASS`, `REVIEW` or `FAIL`. `record.report()` is the
reviewer's view: it shows only the claims that need a look, each next to the
source it lost to. See {func}`groundlens.verify` for every argument.

## Choose the policy for the task

Use the default for numeric claims in prose, the [field policy](../design/field-verifiers.md)
for supported JSON fields and the [calculation policy](calculations.md) for one
derived amount or time interval. For several independent drafts under the same
policy, see [batch verification](../getting-started/quickstart.md#check-several-answers-in-python).

## Say what the request is about

If your application knows what the question is about (the company, the
customer, the contract and its version), pass it as `scope` and give every
source its provenance. A figure taken only from a passage outside that scope
then fails, even though the figure exists in the sources:

```{code-block} python
record = verify(
    answer,
    [("10k#p114", text, {"entity": "UPS", "year": "2016"})],   # (id, text, provenance)
    scope={"entity": "UPS"},
    locale="en",
)
```

See [Scope and provenance](../concepts/scope.md) for what the check does and
does not do.

## Numbers are compared as quantities

Verification is not string matching. A paraphrase with the right numbers passes,
because the numeric verifier reads quantities, not text:

```{code-block} python
ok = verify(
    "Die Leitung ist 1,2 km lang; der Siedepunkt liegt bei 212 °F.",
    [("bericht", "Länge der Leitung: 1200 m. Siedepunkt: 100 °C.")],
    locale="de",
)
print(ok.decision)   # the km/m and °F/°C pairs agree
```

## The same mistake in five languages

The number format changes by language; the verdict does not. Reading `10.000`
as `1.000` is caught whether the source is English, German, French, Spanish or
Italian, as long as `locale` matches the documents.

```{code-block} python
cases = {
    "en": ("The total is 10,000 dollars.", "The invoice total is 1,000 dollars."),
    "de": ("Der Betrag beläuft sich auf 10.000 Euro.", "Der Betrag beträgt 1.000 Euro."),
    "es": ("El importe asciende a 10.000 euros.", "El importe es de 1.000 euros."),
}
for locale, (source, answer) in cases.items():
    r = verify(answer, [("doc", source)], locale=locale)
    print(locale, r.decision)      # FAIL in every language
```

A runnable, multi-language version of this is the first example notebook in the
repository, under `examples/notebooks/`.
