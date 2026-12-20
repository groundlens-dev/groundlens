// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
// SPDX-License-Identifier: Apache-2.0

//! Trusted, versioned instructions for reading one record.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundingMode {
    HalfUp,
    HalfEven,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalculationRounding {
    pub places: u8,
    pub mode: RoundingMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldBinding {
    pub path: String,
    #[serde(default)]
    pub local_date: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Derived {
    pub template: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub financial_grammar: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reconcile: Option<std::collections::BTreeMap<String, Vec<String>>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<std::collections::BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer_format: Option<AnswerFormat>,
    pub operation: String,
    pub left: String,
    pub right: String,
    #[serde(default)]
    pub rounding: Option<CalculationRounding>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnswerFormat {
    EnUs,
    DeDe,
    FrFr,
}
