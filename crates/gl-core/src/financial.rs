// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
// SPDX-License-Identifier: Apache-2.0

//! Bounded English grammar. Expand trusted policy text, never the answer.
use crate::bindings::Derived;

fn year(s: &str) -> Option<u16> {
    (s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
        .filter(|n| *n >= 1000)
}

impl Derived {
    /// Generate only equivalent assertions for a recognized financial template.
    pub fn financial_patterns(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !self.financial_grammar {
            return out;
        }
        let t = self.template.as_str();
        let value = "{value}";
        if self.operation == "subtract" {
            if t == "Gross profit was {value} USD." {
                for verb in ["totaled", "totalled", "stood at", "amounted to"] {
                    out.push(format!("Gross profit {verb} {value} USD."));
                }
                out.push(format!("Gross profit: {value} USD."));
                return out;
            }
            if let Some(y) = t
                .strip_prefix("At year-end ")
                .and_then(|s| s.strip_suffix(", working capital stood at {value} USD."))
                .and_then(year)
            {
                for verb in ["was", "stood at", "totaled", "totalled", "amounted to"] {
                    for when in [format!("at year-end {y}"), format!("at the end of {y}")] {
                        out.push(format!("Working capital {verb} {value} USD {when}."));
                    }
                    out.push(format!("Year-end {y} working capital {verb} {value} USD."));
                }
                return out;
            }
        }
        let growth = self.operation == "percent_change" && self.rounding.is_some_and(|r| r.places == 2);
        let dates = if growth {
            t.strip_prefix("Current assets changed by {value}% from year-end ")
                .and_then(|s| s.strip_suffix(", rounded to two decimals."))
        } else if self.operation == "subtract" {
            t.strip_prefix("Current assets changed by {value} USD from year-end ")
                .and_then(|s| s.strip_suffix('.'))
        } else {
            None
        };
        let Some((a, b)) = dates.and_then(|s| s.split_once(" to year-end ")) else { return out };
        let (Some(a), Some(b)) = (year(a), year(b)) else { return out };
        if a >= b {
            return out;
        }
        let units = if growth { "% (rounded to two decimal places)" } else { " USD" };
        for verb in ["was", "amounted to"] {
            for span in [
                format!("Between year-end {a} and year-end {b}"),
                format!("From year-end {a} to year-end {b}"),
            ] {
                out.push(format!("{span}, the change in current assets {verb} {value}{units}."));
            }
            if growth && b == a + 1 {
                for noun in ["growth", "change"] {
                    out.push(format!(
                        "Year-over-year {noun} in current assets for {b} {verb} {value}{units}."
                    ));
                }
            }
        }
        out
    }
}
