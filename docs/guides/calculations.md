# Verify a calculated answer

Use `groundlens_calculations_v1` when you have one trusted operation and
two operands and need to check a single proposed result. A ledger can supply
the two balances even when the answer only contains the difference.

```python
import json
from groundlens import verify

source = json.dumps({"operation": "subtract", "left": "5829", "right": "5735"})
result = verify("94", [("ledger", source)], policy="groundlens_calculations_v1")
assert result.decision == "PASS"
print(result.evidence[0].rationale)
```

The caller selects the operation and supplies the operands in the same unit.
Never let the answer under test supply its own evidence. The check cannot
establish whether an upstream system chose the right accounts, units or rows.
Provide exactly one source in total. If you request a scope, its provenance
must match. Extra sources, even out-of-scope ones, result in REVIEW.
The JSON object accepts only `operation`, `left` and `right`, all strings.
Leave the question unset or use the operation name. A small set of elapsed-time
questions is also recognized, as shown below.

| Operation | Meaning of left and right | Expected result |
|---|---|---|
| `add` | two amounts | left + right |
| `subtract` | final, initial | left − right |
| `ratio` | numerator, denominator | left / right |
| `percent_change` | positive initial, final | 100 × (right − left) / left |
| `margin` | positive revenue, nonnegative cost | 100 × (left − right) / left |
| `discount` | positive list price, nonnegative sale price | 100 × (left − right) / left |
| `months` | start, end in YYYY-MM or two month names in the same year | calendar month distance |
| `days` | start, end in YYYY-MM-DD | elapsed days |
| `hours`, `minutes` | start, end as HH:MM on one day or YYYY-MM-DDTHH:MMZ | whole elapsed hours or minutes |

Use decimal strings with an optional minus sign, up to 18 integer and
9 fractional digits. Use a period for decimals and no grouping separators.
Use the same format for the answer. A percentage result of 25 accepts
`25` or `25%`. A value of `0.25` means a quarter of one percent. No implicit rounding, currency conversions
or local time zones. Non-terminating ratios, unknown operations, overflow,
results requiring more than nine decimal places, invalid dates and negative
time intervals go to REVIEW. A different well-formed number yields FAIL.
Use dates with UTC times to cross midnight. A fractional hour requires a
minutes check. The engine never reads the current date to fill in evidence.

## Check elapsed time

```python
import json
from groundlens import verify

def interval(operation, start, end, answer):
    source = json.dumps({"operation": operation, "left": start, "right": end})
    return verify(answer, [source], policy="groundlens_calculations_v1").decision

assert interval("days", "2024-02-28", "2024-03-01", "2 days") == "PASS"
assert interval("months", "2025-11", "2026-02", "4 months") == "FAIL"
assert interval("minutes", "23:45", "00:15", "30") == "REVIEW"
assert interval("minutes", "2026-12-31T23:45Z", "2027-01-01T00:15Z", "30") == "PASS"
```

The two clock readings alone do not establish that the interval crossed
midnight. Supplying both UTC dates resolves that ambiguity. Use `YYYY-MM`
to compare calendar months. A pair of full dates does not specify how to
count partial months.

## Check candidate answers

```python
from groundlens import verify

source = ["It is December. It happened in March."]
for option in ("8", "9", "10"):
    result = verify(option, source, question="How many months ago did it happen?",
                    policy="groundlens_calculations_v1")
    print(option, result.decision)  # 8 FAIL, 9 PASS, 10 FAIL
```

This narrow template also accepts “Estamos en diciembre. En marzo sucedió
tal cosa.” with “¿Cuánto hace que sucedió tal cosa?”. Month names assume
the same year. For a year boundary use explicit year-months. Include a unit
such as “9 months” or “9 meses” if desired. Additional prose goes to REVIEW.
GroundLens checks each candidate independently. A conservative application
can select a unique supported PASS when all other candidates FAIL.
Otherwise abstain. A REVIEW is not evidence that the option is wrong.

The policy requires `groundlens.arithmetic`, which treats the whole answer as
one claim. Use the existing default policy for free text that already states
the operands and the fields policy for named dates or opening hours.

## Set a rounding contract

The built-in calculation policy requires exact results. For a ledger that
reports two decimal places, select a trusted policy before checking the answer.

```python
import json
from groundlens import verify, validate_policy

policy = """id: financial_rounding
version: 1.0.0
extends: groundlens_calculations_v1
calculation_rounding: {places: 2, mode: half_up}
"""
assert validate_policy(policy)["valid"]
data = json.dumps({"operation": "ratio", "left": "1", "right": "8"})
assert verify("0.13", [data], policy=policy).decision == "PASS"
```

Choose 0–9 places. `half_up` rounds ties away from zero and `half_even`
chooses the even last digit. The engine rounds the computed result once,
then compares the candidate numerically. It never rounds the candidate to
make it fit. Percentages use percentage points. For example, 3.125% becomes
3.13% with two places and `half_up`. Temporal intervals retain their original
precision. The separate `rounding` key applies to the numeric verifier.

## Bind fields and derived statements

Use a reviewed policy for each input schema. Keep policy selection, entity,
period and units under application control. Never accept a mapping supplied
by the answer being verified.

```yaml
id: ticket_dates
version: 1.0.0
extends: groundlens_fields_v1
field_map:
  /closed_at: {path: /request/closed_date, local_date: true}
```

The keys are GroundLens field names. Values specify JSON pointers within a
single record. Supported keys are `/key`, `/status`, `/priority`, `/payment_status`,
`/company`, `/currency`, `/invoice_total`, `/fixVersions`, `/created_at`, `/updated_at`,
`/closed_at`, `/resolved_at` and `/due_date`. A mapped value must exist and
agree with any standard aliases. Use `local_date: true` only for civil dates
or timestamps without a zone, such as `2023-06-30T11:55:32.000`. No zone
conversion is performed.

```yaml
id: balances
version: 1.0.0
extends: groundlens_calculations_v1
derived:
  - template: "Current assets changed by {value}%."
    operation: percent_change
    left: /prior/assets
    right: /current/assets
    rounding: {places: 2, mode: half_even}
```

A template covers the entire normalized statement with exactly one numeric
slot. Put units in the fixed text. Leave the question unset. The two
pointers select operands from one record. Send JSON strings for decimals
or JSON integers for whole numbers. For dated local timestamps use
`calendar_days` to count calendar boundaries, independent of elapsed hours.
A derived policy uses per-rule rounding instead of `calculation_rounding`.
A calculation-only policy sends unmatched or ambiguous statements to REVIEW.
In a mixed policy, unmatched text follows the field checks. Include
`groundlens.arithmetic` in both decision lists when adding rules to a field
policy. The receipt includes the source pointers. The policy hash covers
the bindings and rounding settings.

See the [service request](https://github.com/groundlens-dev/groundlens/blob/main/examples/bindings/service.yaml)
and [financial statement](https://github.com/groundlens-dev/groundlens/blob/main/examples/bindings/financial.yaml)
policies. They cover specified wording only. Test paraphrases separately.

### Bind the calculation to a reporting context

Select the policy from trusted request metadata before reading the answer.
For example, the [scoped policy](https://github.com/groundlens-dev/groundlens/blob/main/examples/bindings/scoped.yaml)
accepts either of two complete sentences about a single annual balance sheet.

```yaml
context:
  /issuer/cik: "50863"
  /balance_date: "2023-12-30"
  /currency: "USD"
answer_format: en_us
aliases:
  - "At year-end 2023, working capital stood at {value} USD."
```

These keys belong on a derived rule. Each context pointer must resolve to
the exact expected JSON string in the same record as the operands. A missing,
mistyped or conflicting value sends the calculation to REVIEW under
`groundlens_calculations_v1`. The evidence identifies the first failing path.
For multi-period comparisons bind each period separately. Never infer an
exact balance date from a month-end bucket. The caller must supply trustworthy
metadata and associate the operands with it.

Each alias must preserve the meaning and unit of the template. An answer must
match exactly one pattern. The engine does not infer paraphrases. The optional
`answer_format` allows ungrouped digits or groups of three in the answer only.

| Format | Example |
| --- | --- |
| omitted | `1234.50` |
| `en_us` | `1,234.50` |
| `de_de` | `1.234,50` |
| `fr_fr` | `1 234,50` (narrow no-break space, U+202F) |

Source decimal strings always use a point and no grouping. A wrong amount
with valid context is a contradiction. Unrecognized formatting needs review.
