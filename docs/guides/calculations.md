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
Use provenance and scope for entity binding. Supply exactly one in-scope
source. Leave the question unset or use the operation name.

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
9 fractional digits and a decimal point. Percentage answers are in percentage
points, with an optional % suffix. No implicit rounding, currency conversions
or local time zones. Non-terminating ratios, unknown operations, overflow,
mixed precision, invalid dates and negative time intervals go to REVIEW.
Use dates with UTC times to cross midnight. A fractional hour requires a
minutes check. The engine never reads the current date to fill in evidence.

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
Only select a unique supported PASS when all other candidates FAIL.
Otherwise abstain. A REVIEW is not evidence that the option is wrong.

The policy requires `groundlens.arithmetic`, which treats the whole answer as
one claim. Use the existing default policy for free text that already states
the operands and the fields policy for named dates or opening hours.
