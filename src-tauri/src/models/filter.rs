//! Filter AST and filter preset types.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Filter expression AST for type-safe filtering.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum FilterExpr {
    /// Field comparison: field op value
    Compare {
        field: String,
        op: CompareOp,
        value: FilterValue,
    },
    /// Logical AND of multiple expressions
    And(Vec<FilterExpr>),
    /// Logical OR of multiple expressions
    Or(Vec<FilterExpr>),
    /// Logical NOT of an expression
    Not(Box<FilterExpr>),
    /// Always true (empty filter)
    True,
    /// Always false
    False,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompareOp {
    Eq,
    Ne,
    Contains,
    StartsWith,
    EndsWith,
    Regex,
    Gt,
    Lt,
    Gte,
    Lte,
    Between,
    Exists,
    NotExists,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FilterValue {
    String(String),
    Number(f64),
    Boolean(bool),
    Null,
    Array(Vec<FilterValue>),
}

/// Named filter preset for saving/loading.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterPreset {
    pub name: String,
    pub description: Option<String>,
    pub expr: FilterExpr,
    pub created_at: String, // ISO8601
    pub updated_at: String,
}

/// Filter state for a source.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterState {
    pub source_id: usize,
    pub expr: Option<FilterExpr>,
    pub preset_name: Option<String>,
}