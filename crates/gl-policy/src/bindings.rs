// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
// SPDX-License-Identifier: Apache-2.0

use super::Policy;
use std::collections::BTreeSet;

fn pointer(s: &str) -> bool {
    s.starts_with('/') && s.len() > 1 && s.split('~').skip(1).all(|part| part.starts_with(['0', '1']))
}

impl Policy {
    pub(super) fn lint_bindings(&self, problems: &mut Vec<String>) {
        let enabled = |id: &str| {
            self.decision.any_contradiction_from.iter().any(|v| v == id)
                && self.decision.unsupported_from.iter().any(|v| v == id)
                && !self.verifiers.forbidden.iter().any(|f| super::glob_matches(f, id))
        };
        let arithmetic = "groundlens.arithmetic";
        let scalar = self.verifiers.required.iter().any(|v| v == arithmetic);
        if self
            .calculation_rounding
            .is_some_and(|r| r.places > 9 || !scalar || !enabled(arithmetic) || !self.derived.is_empty())
        {
            problems.push("calculation_rounding requires a scalar arithmetic policy and 0..9 places".into());
        }
        let mut paths = BTreeSet::new();
        for (name, b) in &self.field_map {
            let channel = match name.as_str() {
                "/created_at" | "/updated_at" | "/closed_at" | "/resolved_at" | "/due_date" => {
                    "groundlens.datetime"
                }
                "/key" | "/status" | "/priority" | "/payment_status" | "/company" | "/currency"
                | "/invoice_total" | "/fixVersions"
                    if !b.local_date =>
                {
                    "groundlens.structured"
                }
                _ => {
                    problems.push(format!("field_map: invalid target or date mode {name}"));
                    continue;
                }
            };
            if scalar || !enabled(channel) || !pointer(&b.path) || !paths.insert(&b.path) {
                problems.push(format!("field_map: invalid, duplicate or disabled binding for {name}"));
            }
        }
        let mut seen = BTreeSet::new();
        for rule in &self.derived {
            let t = &rule.template;
            let temporal =
                matches!(rule.operation.as_str(), "days" | "calendar_days" | "hours" | "minutes" | "months");
            if !enabled(arithmetic)
                || !(temporal
                    || matches!(
                        rule.operation.as_str(),
                        "add" | "subtract" | "ratio" | "percent_change" | "margin" | "discount"
                    ))
                || !pointer(&rule.left)
                || !pointer(&rule.right)
                || rule.left == rule.right
                || rule.rounding.is_some_and(|r| r.places > 9 || temporal)
                || rule.context.as_ref().is_some_and(|ctx| {
                    ctx.is_empty()
                        || ctx.iter().any(|(path, value)| {
                            !pointer(path)
                                || path == &rule.left
                                || path == &rule.right
                                || value.trim().is_empty()
                        })
                })
                || std::iter::once(t).chain(&rule.aliases).any(|pattern| {
                    pattern.matches("{value}").count() != 1
                        || pattern.trim() == "{value}"
                        || !seen.insert(pattern)
                })
            {
                problems.push(format!("derived: invalid or duplicate calculation {t:?}; check templates, context, operation, pointers, rounding and arithmetic decision rules"));
            }
        }
    }
}
