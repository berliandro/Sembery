//! Report rendering and exports.

use std::io::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// SmartPLS-style report threshold colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThresholdTone {
    Good,
    Attention,
    Poor,
}

impl ThresholdTone {
    fn class(self) -> &'static str {
        match self {
            ThresholdTone::Good => "tone-good",
            ThresholdTone::Attention => "tone-attention",
            ThresholdTone::Poor => "tone-poor",
        }
    }
}

/// SmartPLS report thresholds (result color thresholds page, accessed
/// 2026-12-22): green meets the guideline, black needs attention, red does not.
pub fn vif_tone(vif: f64) -> Option<ThresholdTone> {
    if vif.is_nan() {
        None
    } else if !vif.is_finite() || vif > 5.0 {
        Some(ThresholdTone::Poor)
    } else if vif > 3.0 {
        Some(ThresholdTone::Attention)
    } else {
        Some(ThresholdTone::Good)
    }
}

pub fn f2_tone(value: f64) -> Option<ThresholdTone> {
    if value.is_nan() {
        None
    } else if value < 0.02 {
        Some(ThresholdTone::Poor)
    } else if value < 0.15 {
        Some(ThresholdTone::Attention)
    } else {
        Some(ThresholdTone::Good)
    }
}

pub fn loading_tone(value: f64) -> Option<ThresholdTone> {
    if value.is_nan() {
        None
    } else if value >= 0.70 {
        Some(ThresholdTone::Good)
    } else {
        Some(ThresholdTone::Poor)
    }
}

pub fn reliability_tone(value: f64) -> Option<ThresholdTone> {
    if value.is_nan() {
        None
    } else if value >= 0.70 {
        Some(ThresholdTone::Good)
    } else {
        Some(ThresholdTone::Poor)
    }
}

pub fn ave_tone(value: f64) -> Option<ThresholdTone> {
    if value.is_nan() {
        None
    } else if value >= 0.50 {
        Some(ThresholdTone::Good)
    } else {
        Some(ThresholdTone::Poor)
    }
}

pub fn htmt_tone(value: f64) -> Option<ThresholdTone> {
    if value.is_nan() {
        None
    } else if value <= 0.85 {
        Some(ThresholdTone::Good)
    } else if value <= 0.90 {
        Some(ThresholdTone::Attention)
    } else {
        Some(ThresholdTone::Poor)
    }
}

pub fn p_value_tone(value: f64) -> Option<ThresholdTone> {
    if value.is_nan() {
        None
    } else if value <= 0.05 {
        Some(ThresholdTone::Good)
    } else {
        Some(ThresholdTone::Poor)
    }
}

/// One titled report table, optionally with a note above it and per-cell
/// threshold tones for visual review/export.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportSection {
    pub title: String,
    pub note: Option<String>,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    #[serde(default)]
    pub tones: Vec<Vec<Option<ThresholdTone>>>,
}

impl ReportSection {
    /// Builds a section from a title, column headers, and string rows.
    pub fn new(title: impl Into<String>, headers: &[&str], rows: Vec<Vec<String>>) -> Self {
        Self {
            title: title.into(),
            note: None,
            headers: headers.iter().map(|header| (*header).to_string()).collect(),
            rows,
            tones: Vec::new(),
        }
    }

    /// Attaches a note shown above the table.
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Attaches per-cell threshold tones aligned with `rows`.
    pub fn with_tones(mut self, tones: Vec<Vec<Option<ThresholdTone>>>) -> Self {
        self.tones = tones;
        self
    }

    /// Returns the tone for a cell if present.
    pub fn tone(&self, row: usize, column: usize) -> Option<ThresholdTone> {
        self.tones
            .get(row)
            .and_then(|cells| cells.get(column))
            .copied()
            .flatten()
    }
}

/// Formats a number with 3 decimals; non-finite values become `"n/a"`.
pub fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "n/a".to_string();
    }
    let formatted = format!("{value:.3}");
    if formatted == "-0.000" {
        "0.000".to_string()
    } else {
        formatted
    }
}

const MAX_OBJECT_ROWS: usize = 2000;
const MAX_MATRIX_ROWS: usize = 30;
const MAX_MATRIX_COLS: usize = 30;

/// Keys dropped from JSON-derived tables wherever they appear.
fn is_skipped_key(key: &str) -> bool {
    key.starts_with('_')
        || matches!(
            key,
            "scores"
                | "responsibilities"
                | "first_stage_scores"
                | "assignment"
                | "component_names"
                | "ceiling"
        )
}

/// Turns a snake_case field name into Capitalized Words.
fn title_case_key(key: &str) -> String {
    let mut words = Vec::new();
    for part in key.split('_').filter(|part| !part.is_empty()) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            let mut word: String = first.to_uppercase().collect();
            word.push_str(chars.as_str());
            words.push(word);
        }
    }
    if words.is_empty() {
        key.to_string()
    } else {
        words.join(" ")
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    text.chars().take(max_chars).collect()
}

fn truncate_compact_json(value: &serde_json::Value, max_chars: usize) -> String {
    let compact = serde_json::to_string(value).unwrap_or_default();
    truncate_chars(&compact, max_chars)
}

/// Number rendering for summary (Field/Value) tables: integers verbatim,
/// floats with up to 4 decimals, trailing zeros trimmed.
fn format_summary_number(number: &serde_json::Number) -> String {
    if let Some(integer) = number.as_i64() {
        return integer.to_string();
    }
    if let Some(integer) = number.as_u64() {
        return integer.to_string();
    }
    match number.as_f64() {
        Some(value) if value.is_finite() => {
            let formatted = format!("{value:.4}");
            let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
            if trimmed.is_empty() || trimmed == "-" {
                "0".to_string()
            } else {
                trimmed.to_string()
            }
        }
        Some(_) => "n/a".to_string(),
        None => number.to_string(),
    }
}

/// Table-cell number rendering: integers verbatim, floats via [`format_number`].
fn render_number_cell(number: &serde_json::Number) -> String {
    if let Some(integer) = number.as_i64() {
        integer.to_string()
    } else if let Some(integer) = number.as_u64() {
        integer.to_string()
    } else if let Some(value) = number.as_f64() {
        format_number(value)
    } else {
        number.to_string()
    }
}

/// Renders any JSON value as a single table cell.
fn render_cell(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(flag) => flag.to_string(),
        serde_json::Value::Number(number) => render_number_cell(number),
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Array(items) => {
            if items
                .iter()
                .all(|item| !item.is_array() && !item.is_object())
            {
                items
                    .iter()
                    .map(render_cell)
                    .collect::<Vec<String>>()
                    .join(", ")
            } else {
                truncate_compact_json(value, 80)
            }
        }
        serde_json::Value::Object(_) => truncate_compact_json(value, 120),
    }
}

/// Renders a scalar value for a Field/Value summary row.
fn render_summary_scalar(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(flag) => flag.to_string(),
        serde_json::Value::Number(number) => format_summary_number(number),
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => render_cell(value),
    }
}

/// Renders an array of scalars for one summary row.
fn render_array_scalars_summary(items: &[serde_json::Value]) -> String {
    if items.len() > 120 {
        return format!("[{} values]", items.len());
    }
    let joined = items
        .iter()
        .map(render_summary_scalar)
        .collect::<Vec<String>>()
        .join(", ");
    truncate_chars(&joined, 400)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArrayKind {
    Empty,
    Objects,
    Matrix,
    Scalars,
    Mixed,
}

fn classify_array(items: &[serde_json::Value]) -> ArrayKind {
    if items.is_empty() {
        ArrayKind::Empty
    } else if items.iter().all(|item| item.is_object()) {
        ArrayKind::Objects
    } else if items.iter().all(|item| item.is_array()) {
        ArrayKind::Matrix
    } else if items
        .iter()
        .all(|item| !item.is_array() && !item.is_object())
    {
        ArrayKind::Scalars
    } else {
        ArrayKind::Mixed
    }
}

fn empty_section(label: &str) -> ReportSection {
    ReportSection::new(
        label.to_string(),
        &["Field", "Value"],
        vec![vec!["(empty)".to_string(), String::new()]],
    )
}

/// Builds a table from an array of JSON objects, or `None` if every key is skipped.
fn section_from_object_array(title: String, items: &[serde_json::Value]) -> Option<ReportSection> {
    let objects: Vec<&serde_json::Map<String, serde_json::Value>> = items
        .iter()
        .filter_map(serde_json::Value::as_object)
        .collect();
    let mut columns: Vec<String> = Vec::new();
    for object in &objects {
        for key in object.keys() {
            if !is_skipped_key(key) && !columns.contains(key) {
                columns.push(key.clone());
            }
        }
    }
    if columns.is_empty() {
        return None;
    }
    let total = objects.len();
    let header_refs: Vec<&str> = columns.iter().map(String::as_str).collect();
    let rows: Vec<Vec<String>> = objects
        .iter()
        .take(MAX_OBJECT_ROWS)
        .map(|object| {
            columns
                .iter()
                .map(|column| object.get(column).map_or_else(String::new, render_cell))
                .collect()
        })
        .collect();
    let mut section = ReportSection::new(title, &header_refs, rows);
    if total > MAX_OBJECT_ROWS {
        section.note = Some(format!("Showing first {MAX_OBJECT_ROWS} of {total} rows."));
    }
    Some(section)
}

/// Builds a matrix section from an array of arrays.
fn section_from_matrix(title: String, items: &[serde_json::Value]) -> ReportSection {
    let rows_values: Vec<&Vec<serde_json::Value>> = items
        .iter()
        .filter_map(serde_json::Value::as_array)
        .collect();
    let full_cols = rows_values.iter().map(|row| row.len()).max().unwrap_or(0);
    let col_count = full_cols.min(MAX_MATRIX_COLS);
    let full_rows = rows_values.len();

    let mut headers = vec!["#".to_string()];
    for column in 1..=col_count {
        headers.push(format!("C{column}"));
    }
    let header_refs: Vec<&str> = headers.iter().map(String::as_str).collect();

    let rows: Vec<Vec<String>> = rows_values
        .iter()
        .take(MAX_MATRIX_ROWS)
        .enumerate()
        .map(|(row_index, row)| {
            let mut cells = vec![(row_index + 1).to_string()];
            for cell in row.iter().take(col_count) {
                cells.push(match cell {
                    serde_json::Value::Number(number) => number
                        .as_f64()
                        .map_or_else(|| render_number_cell(number), format_number),
                    other => render_cell(other),
                });
            }
            cells.resize(col_count + 1, String::new());
            cells
        })
        .collect();

    let note = match (full_rows > MAX_MATRIX_ROWS, full_cols > MAX_MATRIX_COLS) {
        (false, false) => None,
        (true, false) => Some(format!(
            "Showing first {MAX_MATRIX_ROWS} of {full_rows} rows."
        )),
        (false, true) => Some(format!(
            "Showing first {MAX_MATRIX_COLS} of {full_cols} columns."
        )),
        (true, true) => Some(format!(
            "Showing first {MAX_MATRIX_ROWS} of {full_rows} rows and first \
             {MAX_MATRIX_COLS} of {full_cols} columns."
        )),
    };

    let mut section = ReportSection::new(title, &header_refs, rows);
    section.note = note;
    section
}

/// Builds a Field/Value table from the scalar fields of a nested object.
fn section_from_nested_object(
    title: String,
    object: &serde_json::Map<String, serde_json::Value>,
) -> Option<ReportSection> {
    let mut rows = Vec::new();
    for (key, field) in object.iter() {
        if is_skipped_key(key) || field.is_array() || field.is_object() {
            continue;
        }
        rows.push(vec![key.clone(), render_summary_scalar(field)]);
    }
    if rows.is_empty() {
        None
    } else {
        Some(ReportSection::new(title, &["Field", "Value"], rows))
    }
}

/// Converts an arbitrary saved result JSON value into report tables.
///
/// Scalar fields are collected into one `"{label}: Summary"` Field/Value
/// section; arrays and nested objects become their own sections. Keys named
/// `scores`, `responsibilities`, `first_stage_scores`, `assignment`,
/// `component_names`, or `ceiling`, and any key starting with `_`, are skipped
/// at every level.
pub fn sections_from_json(label: &str, value: &serde_json::Value) -> Vec<ReportSection> {
    use serde_json::Value;

    match value {
        Value::Object(map) => {
            let mut summary_rows: Vec<Vec<String>> = Vec::new();
            let mut sections: Vec<ReportSection> = Vec::new();
            for (key, field) in map.iter() {
                if is_skipped_key(key) {
                    continue;
                }
                match field {
                    Value::Array(items) => match classify_array(items) {
                        ArrayKind::Objects => {
                            let title = format!("{label}: {}", title_case_key(key));
                            if let Some(section) = section_from_object_array(title, items) {
                                sections.push(section);
                            }
                        }
                        ArrayKind::Matrix => {
                            let title = format!("{label}: {}", title_case_key(key));
                            sections.push(section_from_matrix(title, items));
                        }
                        ArrayKind::Scalars | ArrayKind::Empty => {
                            summary_rows
                                .push(vec![key.clone(), render_array_scalars_summary(items)]);
                        }
                        ArrayKind::Mixed => {
                            summary_rows
                                .push(vec![key.clone(), truncate_chars(&render_cell(field), 400)]);
                        }
                    },
                    Value::Object(nested) => {
                        let title = format!("{label}: {}", title_case_key(key));
                        if let Some(section) = section_from_nested_object(title, nested) {
                            sections.push(section);
                        }
                    }
                    _ => {
                        summary_rows.push(vec![key.clone(), render_summary_scalar(field)]);
                    }
                }
            }
            if !summary_rows.is_empty() {
                sections.insert(
                    0,
                    ReportSection::new(
                        format!("{label}: Summary"),
                        &["Field", "Value"],
                        summary_rows,
                    ),
                );
            }
            if sections.is_empty() {
                vec![empty_section(label)]
            } else {
                sections
            }
        }
        Value::Array(items) => match classify_array(items) {
            ArrayKind::Objects => section_from_object_array(label.to_string(), items)
                .map_or_else(|| vec![empty_section(label)], |section| vec![section]),
            ArrayKind::Matrix => vec![section_from_matrix(label.to_string(), items)],
            ArrayKind::Scalars | ArrayKind::Empty => vec![ReportSection::new(
                format!("{label}: Summary"),
                &["Field", "Value"],
                vec![vec![label.to_string(), render_array_scalars_summary(items)]],
            )],
            ArrayKind::Mixed => vec![ReportSection::new(
                format!("{label}: Summary"),
                &["Field", "Value"],
                vec![vec![
                    label.to_string(),
                    truncate_chars(&render_cell(value), 400),
                ]],
            )],
        },
        _ => vec![ReportSection::new(
            format!("{label}: Summary"),
            &["Field", "Value"],
            vec![vec![label.to_string(), render_summary_scalar(value)]],
        )],
    }
}

/// Builds a square matrix section with construct names down the side.
fn matrix_section(title: &str, construct_names: &[String], matrix: &[Vec<f64>]) -> ReportSection {
    let count = matrix.len().max(construct_names.len());
    let names: Vec<String> = (0..count)
        .map(|index| {
            construct_names
                .get(index)
                .cloned()
                .unwrap_or_else(|| format!("C{}", index + 1))
        })
        .collect();
    let mut headers = vec!["Construct".to_string()];
    headers.extend(names.iter().cloned());
    let header_refs: Vec<&str> = headers.iter().map(String::as_str).collect();
    let rows: Vec<Vec<String>> = names
        .iter()
        .enumerate()
        .map(|(row_index, name)| {
            let mut cells = vec![name.clone()];
            for column_index in 0..count {
                cells.push(format_number(
                    matrix
                        .get(row_index)
                        .and_then(|row| row.get(column_index))
                        .copied()
                        .unwrap_or(f64::NAN),
                ));
            }
            cells
        })
        .collect();
    ReportSection::new(title, &header_refs, rows)
}

/// Builds an HTMT matrix with discriminant-validity threshold tones.
fn htmt_matrix_section(construct_names: &[String], matrix: &[Vec<f64>]) -> ReportSection {
    let count = matrix.len().max(construct_names.len());
    let names: Vec<String> = (0..count)
        .map(|index| {
            construct_names
                .get(index)
                .cloned()
                .unwrap_or_else(|| format!("C{}", index + 1))
        })
        .collect();
    let mut headers = vec!["Construct".to_string()];
    headers.extend(names.iter().cloned());
    let header_refs: Vec<&str> = headers.iter().map(String::as_str).collect();
    let mut rows = Vec::new();
    let mut tones = Vec::new();
    for (row_index, name) in names.iter().enumerate() {
        let mut cells = vec![name.clone()];
        let mut row_tones = vec![None];
        for column_index in 0..count {
            let value = matrix
                .get(row_index)
                .and_then(|row| row.get(column_index))
                .copied()
                .unwrap_or(f64::NAN);
            cells.push(format_number(value));
            row_tones.push(if row_index == column_index || value == 0.0 {
                None
            } else {
                htmt_tone(value)
            });
        }
        rows.push(cells);
        tones.push(row_tones);
    }
    ReportSection::new(
        "Heterotrait-monotrait ratio (HTMT) - Matrix",
        &header_refs,
        rows,
    )
    .with_tones(tones)
}

/// Builds the PLS result sections matching the SmartPLS 4 result report
/// structure (model fit, validity/reliability, paths, discriminant validity,
/// collinearity VIF, f-square, outer weights/loadings and cross-loadings).
pub fn sections_from_pls(
    _title: &str,
    result: &pls_core::algorithm::PlsResult,
) -> Vec<ReportSection> {
    let construct_name = |index: usize| {
        result
            .construct_names
            .get(index)
            .cloned()
            .unwrap_or_else(|| format!("C{}", index + 1))
    };

    let fit = &result.model_fit;
    let srmr_estimated = if fit.srmr != 0.0 {
        fit.srmr
    } else {
        result.srmr
    };
    let srmr_saturated = if fit.srmr_saturated != 0.0 {
        fit.srmr_saturated
    } else {
        result.srmr
    };
    let d_uls_saturated = if fit.d_uls_saturated != 0.0 {
        fit.d_uls_saturated
    } else {
        fit.d_uls
    };
    let d_g_saturated = if fit.d_g_saturated != 0.0 {
        fit.d_g_saturated
    } else {
        fit.d_g
    };
    let chi_square_saturated = if fit.chi_square_saturated != 0.0 {
        fit.chi_square_saturated
    } else {
        fit.chi_square
    };
    let df_saturated = if fit.df_saturated != 0 {
        fit.df_saturated
    } else {
        fit.df
    };
    let nfi_saturated = if fit.nfi_saturated != 0.0 {
        fit.nfi_saturated
    } else {
        fit.nfi
    };
    let model_note = format!(
        "SRMR: {}; converged: {}; iterations: {}",
        format_number(srmr_estimated),
        result.converged,
        result.iterations
    );
    let model_fit_rows = vec![
        vec![
            "SRMR".to_string(),
            format_number(srmr_saturated),
            format_number(srmr_estimated),
        ],
        vec![
            "d_ULS".to_string(),
            format_number(d_uls_saturated),
            format_number(fit.d_uls),
        ],
        vec![
            "d_G".to_string(),
            format_number(d_g_saturated),
            format_number(fit.d_g),
        ],
        vec![
            "Chi-square".to_string(),
            format_number(chi_square_saturated),
            format_number(fit.chi_square),
        ],
        vec![
            "df".to_string(),
            df_saturated.to_string(),
            fit.df.to_string(),
        ],
        vec![
            "NFI".to_string(),
            format_number(nfi_saturated),
            format_number(fit.nfi),
        ],
        vec![
            "Converged".to_string(),
            result.converged.to_string(),
            "-".to_string(),
        ],
        vec![
            "Iterations".to_string(),
            result.iterations.to_string(),
            "-".to_string(),
        ],
    ];
    let model_fit = ReportSection::new(
        "Model fit",
        &["Field", "Saturated model", "Estimated model"],
        model_fit_rows,
    )
    .with_note(model_note);

    let mut validity_rows: Vec<Vec<String>> = Vec::new();
    let mut validity_tones: Vec<Vec<Option<ThresholdTone>>> = Vec::new();
    for (index, metric) in result.metrics.iter().enumerate() {
        let r2_adj = result.r2_adjusted.get(index).copied().unwrap_or(f64::NAN);
        validity_rows.push(vec![
            if metric.name.is_empty() {
                construct_name(index)
            } else {
                metric.name.clone()
            },
            format!("{:?}", metric.mode),
            format_number(metric.alpha),
            format_number(metric.rho_a),
            format_number(metric.rho_c),
            format_number(metric.ave),
            format_number(result.r2.get(index).copied().unwrap_or(f64::NAN)),
            format_number(r2_adj),
        ]);
        validity_tones.push(vec![
            None,
            None,
            reliability_tone(metric.alpha),
            reliability_tone(metric.rho_a),
            reliability_tone(metric.rho_c),
            ave_tone(metric.ave),
            None,
            None,
        ]);
    }
    let validity = ReportSection::new(
        "Construct reliability and validity",
        &[
            "Construct",
            "Mode",
            "Cronbach's alpha",
            "Composite reliability (rho_a)",
            "Composite reliability (rho_c)",
            "Average variance extracted (AVE)",
            "R-square",
            "R-square adjusted",
        ],
        validity_rows,
    )
    .with_tones(validity_tones);

    let mut path_rows: Vec<Vec<String>> = Vec::new();
    for (from, row) in result.path_matrix.iter().enumerate() {
        for (to, &direct) in row.iter().enumerate() {
            if direct.abs() > 1e-12 {
                let total = result
                    .total_effects
                    .get(from)
                    .and_then(|effect_row| effect_row.get(to))
                    .copied()
                    .unwrap_or(f64::NAN);
                path_rows.push(vec![
                    construct_name(from),
                    construct_name(to),
                    format_number(direct),
                    format_number(total - direct),
                    format_number(total),
                ]);
            }
        }
    }
    let paths = ReportSection::new(
        "Path coefficients",
        &["From", "To", "Direct", "Indirect", "Total"],
        path_rows,
    );

    let fornell_larcker = matrix_section(
        "Fornell-Larcker criterion",
        &result.construct_names,
        &result.fornell_larcker,
    );
    let htmt = htmt_matrix_section(&result.construct_names, &result.htmt);

    let mut outer_rows: Vec<Vec<String>> = Vec::new();
    let mut outer_tones: Vec<Vec<Option<ThresholdTone>>> = Vec::new();
    let mut offset = 0usize;
    for (construct_index, block) in result.weights.iter().enumerate() {
        for (position, &weight) in block.iter().enumerate() {
            let indicator = result
                .indicator_names
                .get(offset + position)
                .cloned()
                .unwrap_or_else(|| {
                    format!("{}[{}]", construct_name(construct_index), position + 1)
                });
            let loading = result
                .loadings
                .get(construct_index)
                .and_then(|block_loadings| block_loadings.get(position))
                .copied()
                .unwrap_or(f64::NAN);
            outer_rows.push(vec![
                construct_name(construct_index),
                indicator,
                format_number(weight),
                format_number(loading),
            ]);
            outer_tones.push(vec![None, None, None, loading_tone(loading)]);
        }
        offset += block.len();
    }
    let outer = ReportSection::new(
        "Outer weights and loadings",
        &["Construct", "Indicator", "Weight", "Loading"],
        outer_rows,
    )
    .with_tones(outer_tones);

    let mut inner_vif_rows: Vec<Vec<String>> = Vec::new();
    let mut inner_vif_tones: Vec<Vec<Option<ThresholdTone>>> = Vec::new();
    for target in 0..result.construct_names.len() {
        let values = result.inner_vif.get(target).cloned().unwrap_or_default();
        let predictors: Vec<String> = result
            .inner_vif_predictors
            .get(target)
            .cloned()
            .filter(|names| names.len() == values.len())
            .unwrap_or_else(|| {
                result
                    .path_matrix
                    .iter()
                    .enumerate()
                    .filter(|(_, row)| row.get(target).copied().unwrap_or(0.0).abs() > 1e-12)
                    .map(|(index, _)| construct_name(index))
                    .collect()
            });
        for (position, value) in values.iter().enumerate() {
            let predictor = predictors
                .get(position)
                .cloned()
                .unwrap_or_else(|| format!("P{}", position + 1));
            inner_vif_rows.push(vec![
                predictor,
                construct_name(target),
                format_number(*value),
            ]);
            inner_vif_tones.push(vec![None, None, vif_tone(*value)]);
        }
    }
    let mut inner_vif_note = None;
    if inner_vif_rows.is_empty() {
        inner_vif_note = Some(
            "No endogenous construct has more than one predictor; inner VIF is not applicable."
                .to_string(),
        );
    }
    let mut inner_vif = ReportSection::new(
        "Collinearity statistics (VIF) - Inner model",
        &["Predictor", "Endogenous construct", "VIF"],
        inner_vif_rows,
    )
    .with_tones(inner_vif_tones);
    if let Some(note) = inner_vif_note {
        inner_vif = inner_vif.with_note(note);
    }

    let mut outer_vif_rows: Vec<Vec<String>> = Vec::new();
    let mut outer_vif_tones: Vec<Vec<Option<ThresholdTone>>> = Vec::new();
    let mut offset = 0usize;
    for (construct_index, block) in result.loadings.iter().enumerate() {
        let values = result
            .outer_vif
            .get(construct_index)
            .cloned()
            .unwrap_or_default();
        for position in 0..block.len() {
            let indicator = result
                .indicator_names
                .get(offset + position)
                .cloned()
                .unwrap_or_else(|| {
                    format!("{}[{}]", construct_name(construct_index), position + 1)
                });
            let value = values.get(position).copied().unwrap_or(f64::NAN);
            outer_vif_rows.push(vec![
                construct_name(construct_index),
                indicator,
                format_number(value),
            ]);
            outer_vif_tones.push(vec![None, None, vif_tone(value)]);
        }
        offset += block.len();
    }
    let outer_vif = ReportSection::new(
        "Collinearity statistics (VIF) - Outer model",
        &["Construct", "Indicator", "VIF"],
        outer_vif_rows,
    )
    .with_tones(outer_vif_tones);

    let mut f2_rows: Vec<Vec<String>> = Vec::new();
    let mut f2_tones: Vec<Vec<Option<ThresholdTone>>> = Vec::new();
    for effect in &result.f2 {
        f2_rows.push(vec![
            effect.from.clone(),
            effect.to.clone(),
            format_number(effect.f2),
        ]);
        f2_tones.push(vec![None, None, f2_tone(effect.f2)]);
    }
    let f2_section = ReportSection::new(
        "f-square",
        &["Predictor", "Endogenous construct", "f²"],
        f2_rows,
    )
    .with_tones(f2_tones);

    let mut cross_rows: Vec<Vec<String>> = Vec::new();
    let mut cross_headers_owned: Vec<String> = vec!["Indicator".to_string()];
    cross_headers_owned.extend(result.construct_names.iter().cloned());
    for (row_index, indicator) in result.indicator_names.iter().enumerate() {
        let mut row = vec![indicator.clone()];
        for target in 0..result.construct_names.len() {
            let value = result
                .cross_loadings
                .get(row_index)
                .and_then(|values| values.get(target))
                .copied()
                .unwrap_or(f64::NAN);
            row.push(format_number(value));
        }
        cross_rows.push(row);
    }
    let header_refs: Vec<&str> = cross_headers_owned.iter().map(String::as_str).collect();
    let cross_loadings = ReportSection::new("Cross-loadings", &header_refs, cross_rows);

    vec![
        model_fit,
        validity,
        paths,
        fornell_larcker,
        htmt,
        inner_vif,
        outer_vif,
        f2_section,
        outer,
        cross_loadings,
    ]
}

/// Dedicated report sections for a saved bootstrap.json result, using
/// SmartPLS-style bootstrapping columns (Original sample, Sample mean, STDEV,
/// T, P, CI low, CI high).
pub fn sections_from_bootstrap(label: &str, value: &serde_json::Value) -> Vec<ReportSection> {
    let summary_row = |prefix: &str,
                       object: &serde_json::Value|
     -> Option<(Vec<String>, Option<ThresholdTone>)> {
        let get = |key: &str| object.get(key).and_then(|v| v.as_f64());
        let estimate = get("estimate")?;
        let mean = get("mean").unwrap_or(f64::NAN);
        let se = get("se").unwrap_or(f64::NAN);
        let t = get("t").unwrap_or(f64::NAN);
        let p = get("p").unwrap_or(f64::NAN);
        let ci_low = get("ci_low").unwrap_or(f64::NAN);
        let ci_high = get("ci_high").unwrap_or(f64::NAN);
        let mut row = Vec::new();
        if !prefix.is_empty() {
            row.push(prefix.to_string());
        }
        row.extend([
            format_number(estimate),
            format_number(mean),
            format_number(se),
            format_number(t),
            format_number(p),
            format_number(ci_low),
            format_number(ci_high),
        ]);
        Some((row, p_value_tone(p)))
    };

    let headers = [
        "Item",
        "Original sample",
        "Sample mean",
        "STDEV",
        "T",
        "P",
        "CI low",
        "CI high",
    ];
    let mut sections = Vec::new();
    let mut extra_sections: Vec<ReportSection> = Vec::new();
    let mut push_summary_section =
        |title: &str,
         items: &[serde_json::Value],
         key: &str,
         label_fn: &dyn Fn(&serde_json::Value) -> String| {
            let mut rows = Vec::new();
            let mut tones = Vec::new();
            for item in items {
                let Some(summary) = item.get(key) else {
                    continue;
                };
                let Some((cells, tone)) = summary_row(&label_fn(item), summary) else {
                    continue;
                };
                let mut row = vec![cells[0].clone()];
                row.extend_from_slice(&cells[1..]);
                let mut row_tones = vec![None; headers.len()];
                if row_tones.len() > 5 {
                    row_tones[5] = tone;
                }
                rows.push(row);
                tones.push(row_tones);
            }
            if !rows.is_empty() {
                sections.push(ReportSection::new(title, &headers, rows).with_tones(tones));
            }
        };
    if let Some(paths) = value.get("paths").and_then(|v| v.as_array()) {
        let path_label = |item: &serde_json::Value| {
            format!(
                "{} -> {}",
                item.get("from").and_then(|v| v.as_str()).unwrap_or(""),
                item.get("to").and_then(|v| v.as_str()).unwrap_or("")
            )
        };
        push_summary_section("Path coefficients", paths, "direct", &path_label);
        push_summary_section("Specific indirect effects", paths, "indirect", &path_label);
        push_summary_section("Total indirect effects", paths, "indirect", &path_label);
        push_summary_section("Total effects", paths, "total", &path_label);
        let interval_rows = |low_key: &str, high_key: &str| -> Vec<Vec<String>> {
            paths
                .iter()
                .filter_map(|item| {
                    let summary = item.get("direct")?;
                    Some(vec![
                        path_label(item),
                        format_number(summary.get(low_key)?.as_f64()?),
                        format_number(summary.get(high_key)?.as_f64()?),
                    ])
                })
                .collect()
        };
        let percentile_rows = interval_rows("percentile_low", "percentile_high");
        if !percentile_rows.is_empty() {
            extra_sections.push(
                ReportSection::new(
                    "Confidence intervals",
                    &["Path", "CI low", "CI high"],
                    percentile_rows,
                )
                .with_note("Percentile bootstrap confidence interval."),
            );
        }
        let bc_rows = interval_rows("bias_corrected_low", "bias_corrected_high");
        if !bc_rows.is_empty() {
            extra_sections.push(
                ReportSection::new(
                    "Confidence intervals bias corrected",
                    &["Path", "CI low", "CI high"],
                    bc_rows,
                )
                .with_note("Bias-corrected percentile bootstrap confidence interval."),
            );
        }
    }
    if let Some(intercepts) = value.get("intercepts").and_then(|v| v.as_array()) {
        let label = |item: &serde_json::Value| {
            format!(
                "{} / {}",
                item.get("construct").and_then(|v| v.as_str()).unwrap_or(""),
                item.get("indicator").and_then(|v| v.as_str()).unwrap_or("")
            )
        };
        push_summary_section("Intercepts", intercepts, "summary", &label);
    }
    if let Some(f2) = value.get("f2").and_then(|v| v.as_array()) {
        let label = |item: &serde_json::Value| {
            format!(
                "{} -> {}",
                item.get("from").and_then(|v| v.as_str()).unwrap_or(""),
                item.get("to").and_then(|v| v.as_str()).unwrap_or("")
            )
        };
        push_summary_section("f-square", f2, "summary", &label);
    }
    if let Some(conditional) = value.get("conditional_effects").and_then(|v| v.as_array()) {
        let label = |item: &serde_json::Value| {
            format!(
                "{} -> {} at {} = {}",
                item.get("from").and_then(|v| v.as_str()).unwrap_or(""),
                item.get("to").and_then(|v| v.as_str()).unwrap_or(""),
                item.get("moderator").and_then(|v| v.as_str()).unwrap_or(""),
                format_number(
                    item.get("moderator_value")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(f64::NAN)
                )
            )
        };
        push_summary_section("Conditional direct effects", conditional, "slope", &label);
    }
    if let Some(interaction) = value.get("interaction").filter(|v| v.is_object()) {
        let label = |item: &serde_json::Value| {
            format!(
                "{} × {} -> {}",
                item.get("from").and_then(|v| v.as_str()).unwrap_or(""),
                item.get("moderator").and_then(|v| v.as_str()).unwrap_or(""),
                item.get("to").and_then(|v| v.as_str()).unwrap_or("")
            )
        };
        push_summary_section(
            "Interaction coefficient",
            std::slice::from_ref(interaction),
            "summary",
            &label,
        );
    }
    if let Some(loadings) = value.get("loadings").and_then(|v| v.as_array()) {
        let label = |item: &serde_json::Value| {
            format!(
                "{} / {}",
                item.get("construct").and_then(|v| v.as_str()).unwrap_or(""),
                item.get("indicator").and_then(|v| v.as_str()).unwrap_or("")
            )
        };
        push_summary_section("Outer loadings", loadings, "summary", &label);
    }
    if let Some(weights) = value.get("weights").and_then(|v| v.as_array()) {
        let label = |item: &serde_json::Value| {
            format!(
                "{} / {}",
                item.get("construct").and_then(|v| v.as_str()).unwrap_or(""),
                item.get("indicator").and_then(|v| v.as_str()).unwrap_or("")
            )
        };
        push_summary_section("Outer weights", weights, "summary", &label);
    }
    if let Some(r2) = value.get("r2").and_then(|v| v.as_array()) {
        let label = |item: &serde_json::Value| {
            item.get("construct")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        push_summary_section("R-square", r2, "summary", &label);
    }
    if let Some(r2_adjusted) = value.get("r2_adjusted").and_then(|v| v.as_array()) {
        let label = |item: &serde_json::Value| {
            item.get("construct")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        push_summary_section("R-square adjusted", r2_adjusted, "summary", &label);
    }
    if let Some(metrics) = value.get("metrics").and_then(|v| v.as_array()) {
        for (key, title) in [
            ("alpha", "Cronbach's alpha (bootstrapping)"),
            ("rho_a", "Composite reliability (rho_a) (bootstrapping)"),
            ("rho_c", "Composite reliability (rho_c) (bootstrapping)"),
            ("ave", "Average variance extracted (AVE) (bootstrapping)"),
        ] {
            let label = |item: &serde_json::Value| {
                item.get("construct")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            push_summary_section(title, metrics, key, &label);
        }
    }
    if let Some(htmt) = value.get("htmt").and_then(|v| v.as_array()) {
        let label = |item: &serde_json::Value| {
            format!(
                "{} / {}",
                item.get("construct_a")
                    .and_then(|v| v.as_str())
                    .unwrap_or(""),
                item.get("construct_b")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
            )
        };
        push_summary_section(
            "Heterotrait-monotrait ratio (HTMT) (bootstrapping)",
            htmt,
            "summary",
            &label,
        );
    }
    sections.extend(extra_sections);
    if sections.is_empty() {
        sections_from_json(label, value)
    } else {
        sections
    }
}

fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn escape_xml(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            other => escaped.push(other),
        }
    }
    escaped
}

const REPORT_CSS: &str = r"
body{margin:0;background:#f7f8fa;color:#111827;font-family:system-ui,-apple-system,'Segoe UI',Roboto,Helvetica,Arial,sans-serif;line-height:1.45}
.container{max-width:1100px;margin:0 auto;padding:2rem 1rem 2.5rem}
h1{font-size:1.75rem;line-height:1.2;margin:0 0 1.25rem;color:#111827}
h2{color:#1a56db;font-size:1.2rem;margin:0 0 .75rem}
.card{background:#ffffff;border:1px solid #e5e7eb;border-radius:12px;padding:1.25rem;margin:0 0 1rem;box-shadow:0 1px 2px rgba(16,24,40,.05)}
table{border-collapse:collapse;width:100%}
th{text-align:left;font-weight:600;color:#374151}
th,td{padding:.45rem .7rem;border-bottom:1px solid #eef0f3;vertical-align:top}
tbody tr:last-child td{border-bottom:none}
.note{color:#6b7280;font-size:.9rem;margin:.6rem 0 0}
td.tone-good{color:#15803d;font-weight:600}
td.tone-attention{color:#111827;font-weight:600}
td.tone-poor{color:#b91c1c;font-weight:600}
.footer{color:#6b7280;text-align:center;font-size:.85rem;padding:0 1rem 2rem}
@media print{body{background:#ffffff}.container{max-width:none}.card{box-shadow:none;break-inside:avoid}}
";

/// Renders the sections as a standalone HTML5 document.
pub fn render_html(title: &str, sections: &[ReportSection]) -> String {
    let escaped_title = escape_html(title);
    let mut out = String::new();
    out.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"UTF-8\">\n");
    out.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    out.push_str(&format!(
        "<title>{escaped_title}</title>\n<style>{REPORT_CSS}</style>\n</head>\n<body>\n"
    ));
    out.push_str("<main class=\"container\">\n");
    out.push_str(&format!("<h1>{escaped_title}</h1>\n"));
    for section in sections {
        out.push_str("<section class=\"card\">\n");
        out.push_str(&format!("<h2>{}</h2>\n", escape_html(&section.title)));
        if let Some(note) = &section.note {
            out.push_str(&format!("<p class=\"note\">{}</p>\n", escape_html(note)));
        }
        if section.rows.is_empty() {
            out.push_str("<p class=\"note\">No data.</p>\n");
        } else {
            out.push_str("<table>\n");
            if !section.headers.is_empty() {
                out.push_str("<thead><tr>");
                for header in &section.headers {
                    out.push_str(&format!("<th>{}</th>", escape_html(header)));
                }
                out.push_str("</tr></thead>\n");
            }
            out.push_str("<tbody>\n");
            for (row_index, row) in section.rows.iter().enumerate() {
                out.push_str("<tr>");
                for (column_index, cell) in row.iter().enumerate() {
                    if let Some(tone) = section.tone(row_index, column_index) {
                        out.push_str(&format!(
                            "<td class=\"{}\">{}</td>",
                            tone.class(),
                            escape_html(cell)
                        ));
                    } else {
                        out.push_str(&format!("<td>{}</td>", escape_html(cell)));
                    }
                }
                out.push_str("</tr>\n");
            }
            out.push_str("</tbody>\n</table>\n");
        }
        out.push_str("</section>\n");
    }
    out.push_str(
        "</main>\n<footer class=\"footer\">Generated by Sembery</footer>\n</body>\n</html>\n",
    );
    out
}

fn escape_markdown_cell(text: &str) -> String {
    text.replace("\r\n", " ")
        .replace(['\n', '\r'], " ")
        .replace('|', "\\|")
}

/// Renders the sections as a Markdown document with GFM tables.
pub fn render_markdown(title: &str, sections: &[ReportSection]) -> String {
    let mut out = format!("# {}\n\n", escape_markdown_cell(title));
    for section in sections {
        out.push_str(&format!("## {}\n\n", escape_markdown_cell(&section.title)));
        if let Some(note) = &section.note {
            out.push_str(&format!("_{}_\n\n", escape_markdown_cell(note)));
        }
        if section.rows.is_empty() {
            out.push_str("_No data._\n\n");
            continue;
        }
        let width = section
            .headers
            .len()
            .max(section.rows.iter().map(Vec::len).max().unwrap_or(0));
        let mut header_cells: Vec<String> = section
            .headers
            .iter()
            .map(|cell| escape_markdown_cell(cell))
            .collect();
        header_cells.resize(width, String::new());
        out.push_str(&format!("| {} |\n", header_cells.join(" | ")));
        let separator = vec!["---".to_string(); width].join(" | ");
        out.push_str(&format!("| {separator} |\n"));
        for row in &section.rows {
            let mut cells: Vec<String> =
                row.iter().map(|cell| escape_markdown_cell(cell)).collect();
            cells.resize(width, String::new());
            out.push_str(&format!("| {} |\n", cells.join(" | ")));
        }
        out.push('\n');
    }
    out
}

fn escape_csv_field(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r') {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

fn manual_csv(records: &[Vec<String>]) -> String {
    if records.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = records
        .iter()
        .map(|record| {
            record
                .iter()
                .map(|field| escape_csv_field(field))
                .collect::<Vec<String>>()
                .join(",")
        })
        .collect();
    format!("{}\n", lines.join("\n"))
}

/// Renders the sections as CSV text: a title record, the headers, the rows,
/// and a blank record per section.
pub fn render_csv(sections: &[ReportSection]) -> String {
    let mut records: Vec<Vec<String>> = Vec::new();
    for section in sections {
        records.push(vec![section.title.clone(), String::new(), String::new()]);
        records.push(section.headers.clone());
        records.extend(section.rows.iter().cloned());
        records.push(Vec::new());
    }

    // Sections vary in width, so the writer must allow flexible records.
    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_writer(Vec::<u8>::new());
    for record in &records {
        if writer.write_record(record).is_err() {
            return manual_csv(&records);
        }
    }
    match writer.into_inner() {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(_) => manual_csv(&records),
    }
}

fn ensure_parent_dir(path: &Path) -> pls_core::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

fn xlsx_error(error: rust_xlsxwriter::XlsxError) -> pls_core::PlsError {
    pls_core::PlsError::Data(format!("xlsx: {error}"))
}

/// Unique, Excel-safe sheet name derived from a section title.
fn sanitize_sheet_name(raw: &str, used: &mut std::collections::HashSet<String>) -> String {
    let mut base: String = raw
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() || ch == ' ' || ch == '_' || ch == '-' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    base = base.trim().to_string();
    base = base.chars().take(24).collect();
    if base.is_empty() {
        base = "Sheet".to_string();
    }
    if !used.contains(&base) {
        used.insert(base.clone());
        return base;
    }
    let mut counter = 1u32;
    loop {
        let suffix = counter.to_string();
        let keep = (31usize).saturating_sub(suffix.len()).min(24);
        let truncated: String = base.chars().take(keep).collect();
        let candidate = format!("{truncated}{suffix}");
        if !used.contains(&candidate) {
            used.insert(candidate.clone());
            return candidate;
        }
        counter += 1;
    }
}

/// Writes the sections to an Excel workbook: an Overview sheet plus one
/// worksheet per section.
pub fn write_xlsx(path: &Path, title: &str, sections: &[ReportSection]) -> pls_core::Result<()> {
    use rust_xlsxwriter::{Color, Format, Workbook};

    ensure_parent_dir(path)?;

    let mut workbook = Workbook::new();
    let mut used_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    used_names.insert("Overview".to_string());
    used_names.insert("History".to_string());

    {
        let worksheet = workbook.add_worksheet();
        worksheet.set_name("Overview").map_err(xlsx_error)?;
        let title_format = Format::new().set_bold().set_font_size(14);
        worksheet
            .write_string_with_format(0, 0, title, &title_format)
            .map_err(xlsx_error)?;
        let note_format = Format::new().set_italic();
        worksheet
            .write_string_with_format(1, 0, "Generated by Sembery", &note_format)
            .map_err(xlsx_error)?;
        worksheet.set_column_width(0, 60.0).map_err(xlsx_error)?;
    }

    let header_format = Format::new()
        .set_bold()
        .set_background_color(Color::RGB(0x00E8_EDF7));

    for section in sections {
        let sheet_name = sanitize_sheet_name(&section.title, &mut used_names);
        let worksheet = workbook.add_worksheet();
        worksheet.set_name(sheet_name).map_err(xlsx_error)?;
        worksheet.set_freeze_panes(1, 0).map_err(xlsx_error)?;

        let col_count = section
            .headers
            .len()
            .max(section.rows.iter().map(Vec::len).max().unwrap_or(0));
        let mut widths = vec![0usize; col_count];
        for (col, header) in section.headers.iter().enumerate() {
            widths[col] = header.chars().count();
        }
        for row in &section.rows {
            for (col, cell) in row.iter().enumerate() {
                if col < widths.len() {
                    widths[col] = widths[col].max(cell.chars().count());
                }
            }
        }
        for (col, &max_len) in widths.iter().enumerate() {
            let col_num = u16::try_from(col).unwrap_or(u16::MAX);
            let width = (max_len as f64 + 2.0).clamp(8.0, 48.0);
            worksheet
                .set_column_width(col_num, width)
                .map_err(xlsx_error)?;
        }

        for (col, header) in section.headers.iter().enumerate() {
            let col_num = u16::try_from(col).unwrap_or(u16::MAX);
            worksheet
                .write_string_with_format(0, col_num, header.clone(), &header_format)
                .map_err(xlsx_error)?;
        }
        for (row_index, row) in section.rows.iter().enumerate() {
            let row_num = u32::try_from(row_index + 1).unwrap_or(u32::MAX);
            for (col, cell) in row.iter().enumerate() {
                let col_num = u16::try_from(col).unwrap_or(u16::MAX);
                worksheet
                    .write_string(row_num, col_num, cell.clone())
                    .map_err(xlsx_error)?;
            }
        }
    }

    workbook.save(path).map_err(xlsx_error)?;
    Ok(())
}

fn docx_paragraph(text: &str, run_properties: &str) -> String {
    if run_properties.is_empty() {
        format!(
            "<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
            escape_xml(text)
        )
    } else {
        format!(
            "<w:p><w:r><w:rPr>{run_properties}</w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
            escape_xml(text)
        )
    }
}

fn docx_cell(text: &str, header: bool) -> String {
    let (cell_properties, run_properties) = if header {
        (
            "<w:tcPr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"E8EDF7\"/></w:tcPr>",
            "<w:rPr><w:b/></w:rPr>",
        )
    } else {
        ("", "")
    };
    format!(
        "<w:tc>{cell_properties}<w:p><w:r>{run_properties}<w:t xml:space=\"preserve\">{}</w:t></w:r></w:p></w:tc>",
        escape_xml(text)
    )
}

fn docx_table(headers: &[String], rows: &[Vec<String>]) -> String {
    const BORDERS: &str = concat!(
        "<w:top w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/>",
        "<w:left w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/>",
        "<w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/>",
        "<w:right w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/>",
        "<w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/>",
        "<w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/>",
    );
    let width = headers
        .len()
        .max(rows.iter().map(Vec::len).max().unwrap_or(0));

    let mut table = format!("<w:tbl><w:tblPr><w:tblBorders>{BORDERS}</w:tblBorders></w:tblPr>");
    if !headers.is_empty() {
        table.push_str("<w:tr>");
        let mut header_cells: Vec<String> = headers.to_vec();
        header_cells.resize(width, String::new());
        for cell in &header_cells {
            table.push_str(&docx_cell(cell, true));
        }
        table.push_str("</w:tr>");
    }
    for row in rows {
        table.push_str("<w:tr>");
        let mut cells: Vec<String> = row.clone();
        cells.resize(width, String::new());
        for cell in &cells {
            table.push_str(&docx_cell(cell, false));
        }
        table.push_str("</w:tr>");
    }
    table.push_str("</w:tbl>");
    table
}

fn docx_error(error: zip::result::ZipError) -> pls_core::PlsError {
    pls_core::PlsError::Data(format!("docx: {error}"))
}

fn write_docx_entry(
    zip: &mut zip::ZipWriter<std::fs::File>,
    name: &str,
    contents: &[u8],
) -> pls_core::Result<()> {
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file(name, options).map_err(docx_error)?;
    zip.write_all(contents)
        .map_err(|error| pls_core::PlsError::Data(format!("docx: {error}")))?;
    Ok(())
}

/// Writes the sections as a minimal Word (.docx) document.
pub fn write_docx(path: &Path, title: &str, sections: &[ReportSection]) -> pls_core::Result<()> {
    ensure_parent_dir(path)?;

    let mut document = String::new();
    document.push_str(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
         <w:body>",
    );
    document.push_str(&docx_paragraph(title, "<w:b/><w:sz w:val=\"36\"/>"));
    for section in sections {
        document.push_str(&docx_paragraph(
            &section.title,
            "<w:b/><w:sz w:val=\"28\"/>",
        ));
        if let Some(note) = &section.note {
            document.push_str(&docx_paragraph(
                note,
                "<w:i/><w:color w:val=\"666666\"/><w:sz w:val=\"18\"/>",
            ));
        }
        if section.rows.is_empty() && section.headers.is_empty() {
            document.push_str(&docx_paragraph("No data.", ""));
        } else {
            document.push_str(&docx_table(&section.headers, &section.rows));
        }
    }
    document.push_str(
        "<w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/>\
         <w:pgMar w:top=\"1134\" w:right=\"1134\" w:bottom=\"1134\" w:left=\"1134\" \
         w:header=\"567\" w:footer=\"567\" w:gutter=\"0\"/></w:sectPr>",
    );
    document.push_str("</w:body></w:document>");

    const CONTENT_TYPES: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Override PartName=\"/word/document.xml\" \
        ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
        </Types>";
    const RELATIONSHIPS: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" \
        Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" \
        Target=\"word/document.xml\"/></Relationships>";

    let file = std::fs::File::create(path)?;
    let mut zip = zip::ZipWriter::new(file);
    write_docx_entry(&mut zip, "[Content_Types].xml", CONTENT_TYPES.as_bytes())?;
    write_docx_entry(&mut zip, "_rels/.rels", RELATIONSHIPS.as_bytes())?;
    write_docx_entry(&mut zip, "word/document.xml", document.as_bytes())?;
    zip.finish().map_err(docx_error)?;
    Ok(())
}

/// Dedicated PLSpredict report sections: MV and LV summaries (PLS-SEM vs LM
/// and IA benchmarks), observation-level predictions/errors and error
/// histograms with SmartPLS-style threshold tones.
pub fn sections_from_predict(label: &str, value: &serde_json::Value) -> Vec<ReportSection> {
    let folds = value.get("folds").and_then(|v| v.as_u64()).unwrap_or(0);
    let repetitions = value
        .get("repetitions")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    // Legacy result files did not record a prediction type and used direct
    // predecessors for the benchmarks.
    let prediction_type = match value.get("prediction_type").and_then(|v| v.as_str()) {
        Some("earliest_antecedents") => "Earliest antecedents",
        Some("direct_antecedents") => "Direct antecedents",
        _ => "Direct antecedents (legacy result file)",
    };
    let summary = ReportSection::new(
        format!("{label} · PLSpredict Setting"),
        &["Field", "Value"],
        vec![
            vec!["Folds".to_string(), folds.to_string()],
            vec!["Repetitions".to_string(), repetitions.to_string()],
            vec!["Prediction type".to_string(), prediction_type.to_string()],
            vec![
                "Benchmarks".to_string(),
                "PLS-SEM vs. Linear model (LM) and Indicator average (IA)".to_string(),
            ],
        ],
    );
    let error_tone = |ours: f64, benchmark: f64| {
        if !ours.is_finite() || !benchmark.is_finite() {
            None
        } else if ours <= benchmark {
            Some(ThresholdTone::Good)
        } else {
            Some(ThresholdTone::Poor)
        }
    };
    let q2_tone = |q2: f64| {
        if !q2.is_finite() {
            None
        } else if q2 > 0.0 {
            Some(ThresholdTone::Good)
        } else {
            Some(ThresholdTone::Poor)
        }
    };

    let mut rows = Vec::new();
    let mut tones = Vec::new();
    if let Some(indicators) = value.get("indicators").and_then(|v| v.as_array()) {
        for item in indicators {
            let number = |key: &str| item.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
            let q2 = number("q2_predict");
            let rmse = number("rmse");
            let mae = number("mae");
            let mape = number("mape");
            let lm_rmse = number("lm_rmse");
            let lm_mae = number("lm_mae");
            let lm_mape = number("lm_mape");
            let ia_rmse = number("ia_rmse");
            let ia_mae = number("ia_mae");
            let ia_mape = number("ia_mape");
            rows.push(vec![
                item.get("indicator")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                item.get("construct")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                format_number(q2),
                format_number(rmse),
                format_number(mae),
                format_number(mape),
                format_number(lm_rmse),
                format_number(lm_mae),
                format_number(lm_mape),
                format_number(ia_rmse),
                format_number(ia_mae),
                format_number(ia_mape),
            ]);
            let worst = |ours: f64, a: f64, b: f64| -> Option<ThresholdTone> {
                let mut available = Vec::new();
                if a.is_finite() {
                    available.push(error_tone(ours, a));
                }
                if b.is_finite() {
                    available.push(error_tone(ours, b));
                }
                if available.is_empty() {
                    None
                } else if available.contains(&Some(ThresholdTone::Poor)) {
                    Some(ThresholdTone::Poor)
                } else if available
                    .iter()
                    .all(|tone| *tone == Some(ThresholdTone::Good))
                {
                    Some(ThresholdTone::Good)
                } else {
                    None
                }
            };
            tones.push(vec![
                None,
                None,
                q2_tone(q2),
                worst(rmse, lm_rmse, ia_rmse),
                worst(mae, lm_mae, ia_mae),
                worst(mape, lm_mape, ia_mape),
                None,
                None,
                None,
                None,
                None,
                None,
            ]);
        }
    }
    let table = ReportSection::new(
        "PLSpredict MV summary (PLS-SEM vs. LM and IA)",
        &[
            "Indicator",
            "Construct",
            "Q²predict",
            "RMSE",
            "MAE",
            "MAPE",
            "LM RMSE",
            "LM MAE",
            "LM MAPE",
            "IA RMSE",
            "IA MAE",
            "IA MAPE",
        ],
        rows.clone(),
    )
    .with_tones(tones.clone())
    .with_note(
        "Q²predict > 0 and PLS-SEM RMSE/MAE/MAPE ≤ LM and IA benchmarks are green; otherwise red. MAPE is reported in percent; IA predicts the training-sample indicator mean.",
    );

    // Dedicated MAPE summary table so the report tree exposes it as its own item.
    let mut mape_rows = Vec::new();
    let mut mape_tones = Vec::new();
    if let Some(indicators) = value.get("indicators").and_then(|v| v.as_array()) {
        for item in indicators {
            let number = |key: &str| item.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
            let mape = number("mape");
            let lm_mape = number("lm_mape");
            let ia_mape = number("ia_mape");
            mape_rows.push(vec![
                item.get("indicator")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                item.get("construct")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                format_number(mape),
                format_number(lm_mape),
                format_number(ia_mape),
            ]);
            let mut tone = None;
            if mape.is_finite() {
                let worse = [lm_mape, ia_mape]
                    .into_iter()
                    .filter(|value| value.is_finite())
                    .fold(f64::NEG_INFINITY, f64::max);
                if worse.is_finite() {
                    tone = error_tone(mape, worse);
                }
            }
            mape_tones.push(vec![None, None, tone, None, None]);
        }
    }
    let mape_table = ReportSection::new(
        "PLSpredict MV MAPE summary",
        &["Indicator", "Construct", "MAPE", "LM MAPE", "IA MAPE"],
        mape_rows,
    )
    .with_tones(mape_tones)
    .with_note(
        "Mean absolute percentage error (percent); MAPE is only defined for non-zero observed indicators.",
    );

    let mut lv_rows = Vec::new();
    let mut lv_tones = Vec::new();
    if let Some(lv_summary) = value.get("lv_summary").and_then(|v| v.as_array()) {
        for item in lv_summary {
            let number = |key: &str| item.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
            let q2 = number("q2_predict");
            let rmse = number("rmse");
            let mae = number("mae");
            let lm_rmse = number("lm_rmse");
            let lm_mae = number("lm_mae");
            let ia_rmse = number("ia_rmse");
            let ia_mae = number("ia_mae");
            lv_rows.push(vec![
                item.get("construct")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                format_number(q2),
                format_number(rmse),
                format_number(mae),
                format_number(lm_rmse),
                format_number(lm_mae),
                format_number(ia_rmse),
                format_number(ia_mae),
            ]);
            let worst = |ours: f64, a: f64, b: f64| -> Option<ThresholdTone> {
                let mut available = Vec::new();
                if a.is_finite() {
                    available.push(error_tone(ours, a));
                }
                if b.is_finite() {
                    available.push(error_tone(ours, b));
                }
                if available.is_empty() {
                    None
                } else if available.contains(&Some(ThresholdTone::Poor)) {
                    Some(ThresholdTone::Poor)
                } else if available
                    .iter()
                    .all(|tone| *tone == Some(ThresholdTone::Good))
                {
                    Some(ThresholdTone::Good)
                } else {
                    None
                }
            };
            lv_tones.push(vec![
                None,
                q2_tone(q2),
                worst(rmse, lm_rmse, ia_rmse),
                worst(mae, lm_mae, ia_mae),
                None,
                None,
                None,
                None,
            ]);
        }
    }
    let lv_table = ReportSection::new(
        "PLSpredict LV summary (PLS-SEM vs. LM and IA)",
        &[
            "Construct",
            "Q²predict",
            "RMSE",
            "MAE",
            "LM RMSE",
            "LM MAE",
            "IA RMSE",
            "IA MAE",
        ],
        lv_rows,
    )
    .with_tones(lv_tones);

    // Observation-level predictions and errors.
    let mut obs_rows = Vec::new();
    let mut obs_tones = Vec::new();
    let mut mv_errors = Vec::new();
    if let Some(observations) = value.get("observations").and_then(|v| v.as_array()) {
        for item in observations {
            let number = |key: &str| item.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
            let error = number("error");
            let lm_error = number("lm_error");
            let ia_error = number("ia_error");
            mv_errors.push(error);
            obs_rows.push(vec![
                item.get("construct")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                item.get("indicator")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                item.get("observation")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0)
                    .to_string(),
                format_number(number("observed")),
                format_number(number("predicted")),
                format_number(error),
                format_number(lm_error),
                format_number(ia_error),
            ]);
            let tone =
                if error.is_finite() && error.abs() <= lm_error.abs().max(ia_error.abs()) + 1e-12 {
                    Some(ThresholdTone::Good)
                } else {
                    Some(ThresholdTone::Poor)
                };
            obs_tones.push(vec![None, None, None, None, None, tone, None, None]);
        }
    }
    let obs_table = ReportSection::new(
        "PLSpredict predictions (observations)",
        &[
            "Construct",
            "Indicator",
            "Observation",
            "Observed",
            "Predicted",
            "Error",
            "LM error",
            "IA error",
        ],
        obs_rows,
    )
    .with_tones(obs_tones);

    let mut lv_obs_rows = Vec::new();
    let mut lv_errors = Vec::new();
    if let Some(observations) = value.get("lv_observations").and_then(|v| v.as_array()) {
        for item in observations {
            let number = |key: &str| item.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
            let error = number("error");
            lv_errors.push(error);
            lv_obs_rows.push(vec![
                item.get("construct")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                item.get("observation")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0)
                    .to_string(),
                format_number(number("observed")),
                format_number(number("predicted")),
                format_number(error),
                format_number(number("lm_error")),
                format_number(number("ia_error")),
            ]);
        }
    }
    let lv_obs_table = ReportSection::new(
        "PLSpredict LV predictions (observations)",
        &[
            "Construct",
            "Observation",
            "Observed",
            "Predicted",
            "Error",
            "LM error",
            "IA error",
        ],
        lv_obs_rows,
    );

    let histogram = |title: &str, errors: &[f64]| -> ReportSection {
        let finite: Vec<f64> = errors
            .iter()
            .copied()
            .filter(|value| value.is_finite())
            .collect();
        let bins = 12usize;
        let mut rows = Vec::with_capacity(bins);
        if finite.is_empty() {
            return ReportSection::new(title, &["Bin low", "Bin high", "Count"], rows);
        }
        let min = finite.iter().copied().fold(f64::INFINITY, f64::min);
        let max = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let width = if max > min {
            (max - min) / bins as f64
        } else {
            1.0
        };
        let mut counts = vec![0usize; bins];
        for value in &finite {
            let raw = ((value - min) / width).floor() as isize;
            let index = raw.clamp(0, bins as isize - 1) as usize;
            counts[index] += 1;
        }
        for (index, count) in counts.iter().enumerate() {
            let low = min + width * index as f64;
            let high = if index + 1 == bins { max } else { low + width };
            rows.push(vec![
                format!("{low:.4}"),
                format!("{high:.4}"),
                count.to_string(),
            ]);
        }
        ReportSection::new(title, &["Bin low", "Bin high", "Count"], rows)
    };

    vec![
        summary,
        table,
        mape_table,
        lv_table,
        obs_table,
        lv_obs_table,
        histogram("PLSpredict MV error histogram", &mv_errors),
        histogram("PLSpredict LV error histogram", &lv_errors),
    ]
}

/// Dedicated CVPAT report sections: overall and per-construct model loss vs
/// both the indicator-average (IA) and linear-model (LM) LV benchmarks, with
/// p-value/difference tones.
pub fn sections_from_cvpat(label: &str, value: &serde_json::Value) -> Vec<ReportSection> {
    let number = |object: &serde_json::Value, key: &str| {
        object.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN)
    };
    let folds = value.get("folds").and_then(|v| v.as_u64()).unwrap_or(0);
    let repetitions = value
        .get("repetitions")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let prediction_type = match value.get("prediction_type").and_then(|v| v.as_str()) {
        Some("earliest_antecedents") => "Earliest antecedents",
        Some("direct_antecedents") => "Direct antecedents",
        _ => "Direct antecedents (legacy result file)",
    };
    let mut sections = Vec::new();
    let comparisons: Vec<serde_json::Value> = value
        .get("comparisons")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    if comparisons.is_empty() {
        // Legacy CVPAT files only stored the LM comparison at top level.
        return legacy_cvpat_sections(label, value, folds, repetitions);
    }
    for comparison in &comparisons {
        let benchmark = comparison
            .get("benchmark")
            .and_then(|v| v.as_str())
            .unwrap_or("Linear model (LM)");
        let benchmark_label = if benchmark.contains("Indicator average") {
            "Indicator average (IA)"
        } else {
            "Linear model (LM)"
        };
        let p = number(comparison, "p_value");
        let difference = number(comparison, "difference");
        let p_tone = if p.is_finite() { p_value_tone(p) } else { None };
        let diff_tone = if !difference.is_finite() {
            None
        } else if difference <= 0.0 {
            Some(ThresholdTone::Good)
        } else {
            Some(ThresholdTone::Poor)
        };
        let summary = ReportSection::new(
            format!("{label} · CVPAT LV summary (PLS-SEM vs. {benchmark_label})"),
            &["Field", "Value"],
            vec![
                vec!["Folds".to_string(), folds.to_string()],
                vec!["Repetitions".to_string(), repetitions.to_string()],
                vec!["Prediction type".to_string(), prediction_type.to_string()],
                vec![
                    "PLS loss".to_string(),
                    format_number(number(comparison, "model_loss")),
                ],
                vec![
                    "Benchmark loss".to_string(),
                    format_number(number(comparison, "benchmark_loss")),
                ],
                vec![
                    "Average loss difference".to_string(),
                    format_number(difference),
                ],
                vec![
                    "t value".to_string(),
                    format_number(number(comparison, "t")),
                ],
                vec![
                    "df".to_string(),
                    comparison
                        .get("df")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0)
                        .to_string(),
                ],
                vec!["p value".to_string(), format_number(p)],
            ],
        )
        .with_note(format!("Benchmark = {benchmark}."));
        let mut rows = Vec::new();
        let mut tones = Vec::new();
        if let Some(constructs) = comparison.get("constructs").and_then(|v| v.as_array()) {
            for item in constructs {
                let model_loss = number(item, "model_loss");
                let benchmark_loss = number(item, "benchmark_loss");
                let diff = number(item, "difference");
                rows.push(vec![
                    item.get("construct")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    format_number(model_loss),
                    format_number(benchmark_loss),
                    format_number(diff),
                ]);
                tones.push(vec![
                    None,
                    None,
                    None,
                    if diff.is_finite() && diff > 0.0 {
                        Some(ThresholdTone::Poor)
                    } else {
                        Some(ThresholdTone::Good)
                    },
                ]);
            }
        }
        rows.push(vec![
            "Overall".to_string(),
            format_number(number(comparison, "model_loss")),
            format_number(number(comparison, "benchmark_loss")),
            format_number(difference),
        ]);
        tones.push(vec![None, None, None, diff_tone.or(p_tone)]);
        let table = ReportSection::new(
            format!("CVPAT loss by construct (PLS-SEM vs. {benchmark_label})"),
            &["Construct", "PLS loss", "Benchmark loss", "Difference"],
            rows,
        )
        .with_tones(tones);
        sections.push(summary);
        sections.push(table);
    }
    sections
}

fn legacy_cvpat_sections(
    label: &str,
    value: &serde_json::Value,
    folds: u64,
    repetitions: u64,
) -> Vec<ReportSection> {
    let number = |key: &str| value.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
    let p = number("p_value");
    let difference = number("difference");
    let p_tone = if p.is_finite() { p_value_tone(p) } else { None };
    let diff_tone = if !difference.is_finite() {
        None
    } else if difference <= 0.0 {
        Some(ThresholdTone::Good)
    } else {
        Some(ThresholdTone::Poor)
    };
    let summary = ReportSection::new(
        format!("{label} · CVPAT LV summary (PLS-SEM vs. Linear model (LM))"),
        &["Field", "Value"],
        vec![
            vec!["Folds".to_string(), folds.to_string()],
            vec!["Repetitions".to_string(), repetitions.to_string()],
            vec![
                "Model loss".to_string(),
                format_number(number("model_loss")),
            ],
            vec![
                "Benchmark loss".to_string(),
                format_number(number("benchmark_loss")),
            ],
            vec![
                "Average loss difference".to_string(),
                format_number(difference),
            ],
            vec!["t value".to_string(), format_number(number("t"))],
            vec![
                "df".to_string(),
                value
                    .get("df")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0)
                    .to_string(),
            ],
            vec!["p value".to_string(), format_number(p)],
        ],
    )
    .with_note("Legacy CVPAT file: linear model (LM) benchmark only.");
    let mut rows = Vec::new();
    let mut tones = Vec::new();
    for item in value
        .get("constructs")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
    {
        let diff = item
            .get("difference")
            .and_then(|v| v.as_f64())
            .unwrap_or(f64::NAN);
        rows.push(vec![
            item.get("construct")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            format_number(
                item.get("model_loss")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(f64::NAN),
            ),
            format_number(
                item.get("benchmark_loss")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(f64::NAN),
            ),
            format_number(diff),
        ]);
        tones.push(vec![
            None,
            None,
            None,
            if diff.is_finite() && diff > 0.0 {
                Some(ThresholdTone::Poor)
            } else {
                Some(ThresholdTone::Good)
            },
        ]);
    }
    rows.push(vec![
        "Overall".to_string(),
        format_number(number("model_loss")),
        format_number(number("benchmark_loss")),
        format_number(difference),
    ]);
    tones.push(vec![None, None, None, diff_tone.or(p_tone)]);
    let table = ReportSection::new(
        "CVPAT loss by construct",
        &["Construct", "PLS loss", "Benchmark loss", "Difference"],
        rows,
    )
    .with_tones(tones);
    vec![summary, table]
}

/// Dedicated IPMA report sections: construct and indicator importance /
/// performance tables with the performance-scale note.
pub fn sections_from_ipma(label: &str, value: &serde_json::Value) -> Vec<ReportSection> {
    let target = value.get("target").and_then(|v| v.as_str()).unwrap_or("");
    let scale_note = value
        .get("performance_scale")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let mut construct_rows = Vec::new();
    if let Some(points) = value.get("points").and_then(|v| v.as_array()) {
        for point in points {
            let number = |key: &str| point.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
            construct_rows.push(vec![
                point
                    .get("construct")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                format_number(number("importance")),
                format_number(number("performance")),
            ]);
        }
    }
    let constructs = ReportSection::new(
        format!("{label} · IPMA [{target}] constructs"),
        &["Construct", "Importance", "Performance"],
        construct_rows,
    );
    let constructs = if let Some(note) = scale_note.clone() {
        constructs.with_note(note)
    } else {
        constructs
    };
    let mut indicator_rows = Vec::new();
    if let Some(indicators) = value.get("indicators").and_then(|v| v.as_array()) {
        for point in indicators {
            let number = |key: &str| point.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
            indicator_rows.push(vec![
                point
                    .get("construct")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                point
                    .get("indicator")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                format_number(number("importance")),
                format_number(number("performance")),
            ]);
        }
    }
    let indicators = ReportSection::new(
        format!("{label} · IPMA [{target}] indicators"),
        &["Construct", "Indicator", "Importance", "Performance"],
        indicator_rows,
    );
    let mut weight_rows = Vec::new();
    if let Some(weights) = value.get("outer_weights").and_then(|v| v.as_array()) {
        for item in weights {
            let number = |key: &str| item.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
            weight_rows.push(vec![
                item.get("construct")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                item.get("indicator")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                format_number(number("standardized_weight")),
                format_number(number("rescaled_weight")),
            ]);
        }
    }
    let mut sections = vec![constructs, indicators];
    if !weight_rows.is_empty() {
        sections.push(ReportSection::new(
            format!("{label} · IPMA [{target}] rescaled outer weights"),
            &[
                "Construct",
                "Indicator",
                "Standardized weight",
                "Rescaled outer weight",
            ],
            weight_rows,
        ));
    }
    if let Some(target_performance) = value.get("target_performance").and_then(|v| v.as_f64()) {
        sections[0].note = Some(match sections[0].note.clone() {
            Some(note) => format!(
                "{note} · Target LV performance: {}",
                format_number(target_performance)
            ),
            None => format!(
                "Target LV performance: {}",
                format_number(target_performance)
            ),
        });
    }
    sections
}

/// Dedicated NCA report sections: effect summary and bottleneck table (NN =
/// condition not necessary for that outcome level).
pub fn sections_from_nca(label: &str, value: &serde_json::Value) -> Vec<ReportSection> {
    let number = |key: &str| value.get(key).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
    let cause = value.get("cause").and_then(|v| v.as_str()).unwrap_or("");
    let outcome = value.get("outcome").and_then(|v| v.as_str()).unwrap_or("");
    let ceiling = value
        .get("ceiling_type")
        .and_then(|v| v.as_str())
        .unwrap_or("ce-fdh");
    let p_value = value
        .get("p_value")
        .and_then(|v| v.as_f64())
        .map(format_number)
        .unwrap_or_else(|| "n/a".to_string());
    let mut summary_rows = vec![
        vec!["Condition".to_string(), cause.to_string()],
        vec!["Outcome".to_string(), outcome.to_string()],
        vec!["Ceiling line".to_string(), ceiling.to_string()],
        vec![
            "Effect size".to_string(),
            format_number(number("effect_size")),
        ],
        vec!["Permutation p value".to_string(), p_value],
    ];
    // Wave 8 NCA diagnostics are appended only when present so legacy NCA JSON
    // reports keep their original summary shape. Missing/null values display n/a.
    let diagnostic_keys = [
        "observations_above_ceiling",
        "accuracy",
        "cr_fdh_slope",
        "cr_fdh_intercept",
        "condition_inefficiency",
        "outcome_inefficiency",
    ];
    let has_diagnostics = diagnostic_keys.iter().any(|key| value.get(*key).is_some());
    if has_diagnostics {
        let observations_above = value
            .get("observations_above_ceiling")
            .and_then(|v| v.as_u64())
            .map(|count| count.to_string())
            .unwrap_or_else(|| "n/a".to_string());
        summary_rows.extend([
            vec!["Observations above ceiling".to_string(), observations_above],
            vec![
                "Accuracy (%)".to_string(),
                format_number(number("accuracy")),
            ],
            vec![
                "CR-FDH slope".to_string(),
                format_number(number("cr_fdh_slope")),
            ],
            vec![
                "CR-FDH intercept".to_string(),
                format_number(number("cr_fdh_intercept")),
            ],
            vec![
                "Condition inefficiency (%)".to_string(),
                format_number(number("condition_inefficiency")),
            ],
            vec![
                "Outcome inefficiency (%)".to_string(),
                format_number(number("outcome_inefficiency")),
            ],
        ]);
    }
    let mut summary = ReportSection::new(
        format!("{label} · NCA effect summary"),
        &["Field", "Value"],
        summary_rows,
    );
    if has_diagnostics {
        summary = summary.with_note(
            "Accuracy and inefficiency values are percentages. Slope and intercept are the CR-FDH line equation in the normalised 0-1 scope used by the ceiling points (raw-scale equation = y_min + y_range * (intercept + slope * (x - x_min) / x_range)).",
        );
    }
    let mut rows = Vec::new();
    if let Some(rows_json) = value.get("bottleneck").and_then(|v| v.as_array()) {
        for row in rows_json {
            let required = row
                .get("required")
                .and_then(|v| v.as_f64())
                .map(format_number)
                .unwrap_or_else(|| "NN".to_string());
            rows.push(vec![
                format_number(
                    row.get("outcome_percent")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(f64::NAN),
                ),
                format_number(
                    row.get("outcome_value")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(f64::NAN),
                ),
                required,
                row.get("count")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0)
                    .to_string(),
                format_number(
                    row.get("percentile")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(f64::NAN),
                ),
            ]);
        }
    }
    let table = ReportSection::new(
        format!("{label} · NCA bottleneck table"),
        &[
            "Outcome %",
            "Outcome value",
            "Required condition level",
            "Count",
            "Percentile",
        ],
        rows,
    )
    .with_note(
        "NN = condition not necessary for this outcome level; Count and Percentile are the observations not reaching the required condition level. The number of rows follows the bottleneck steps setting (default 10).",
    );
    vec![summary, table]
}

/// Target of a SmartPLS-style report tree item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportTreeTarget {
    /// Maps to an index in the flat report section list.
    Section(usize),
    /// Graphical output rendered from the model + PLS result.
    Graphical,
    /// PLS/algorithm setup summary.
    AlgorithmSetup,
    /// Convergence / stop criteria summary.
    AlgorithmStop,
}

/// One node of the nested SmartPLS-shaped results tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportTreeNode {
    pub label: String,
    pub target: Option<ReportTreeTarget>,
    pub children: Vec<ReportTreeNode>,
}

impl ReportTreeNode {
    pub fn group(label: impl Into<String>, children: Vec<ReportTreeNode>) -> Self {
        Self {
            label: label.into(),
            target: None,
            children,
        }
    }

    pub fn leaf(label: impl Into<String>, target: ReportTreeTarget) -> Self {
        Self {
            label: label.into(),
            target: Some(target),
            children: Vec::new(),
        }
    }
}

fn find_section(sections: &[ReportSection], title: &str) -> Option<usize> {
    sections.iter().position(|section| section.title == title)
}

fn find_section_prefix(sections: &[ReportSection], prefix: &str) -> Option<usize> {
    sections
        .iter()
        .position(|section| section.title.starts_with(prefix))
}

fn take_section(sections: &[ReportSection], used: &mut [bool], title: &str) -> Option<usize> {
    let index = find_section(sections, title)?;
    used[index] = true;
    Some(index)
}

fn take_section_prefix(
    sections: &[ReportSection],
    used: &mut [bool],
    prefix: &str,
) -> Option<usize> {
    let index = find_section_prefix(sections, prefix)?;
    used[index] = true;
    Some(index)
}

/// Builds the nested SmartPLS 4 results tree for the active result file:
/// Graphical output, Final results, Quality criteria (with Discriminant
/// validity / Collinearity statistics sub-groups) and Algorithm. Sections
/// that are not explicitly mapped are still surfaced under Other results so
/// no saved output is hidden.
pub fn report_tree(
    file: &str,
    has_graphical: bool,
    sections: &[ReportSection],
) -> Vec<ReportTreeNode> {
    let mut used: Vec<bool> = vec![false; sections.len()];
    let mut nodes = Vec::new();
    if has_graphical {
        nodes.push(ReportTreeNode::leaf(
            "Graphical output",
            ReportTreeTarget::Graphical,
        ));
    }
    if file == "results.json" {
        let mut final_children = Vec::new();
        for (title, label) in [
            ("Path coefficients", "Path coefficients"),
            ("Indirect effects", "Indirect effects"),
            ("Total effects", "Total effects"),
            ("Outer weights and loadings", "Outer weights and loadings"),
            ("Cross-loadings", "Cross-loadings"),
            ("Latent variables", "Latent variables"),
            ("Residuals", "Residuals"),
            ("Conditional direct effects", "Conditional direct effects"),
            (
                "Conditional indirect effects",
                "Conditional indirect effects",
            ),
        ] {
            if let Some(index) = take_section(sections, &mut used, title) {
                final_children.push(ReportTreeNode::leaf(
                    label,
                    ReportTreeTarget::Section(index),
                ));
            }
        }
        if !final_children.is_empty() {
            nodes.push(ReportTreeNode::group("Final results", final_children));
        }
        let mut quality_children = Vec::new();
        let validity = take_section(sections, &mut used, "Construct reliability and validity");
        if let Some(index) = validity {
            quality_children.push(ReportTreeNode::leaf(
                "R-square",
                ReportTreeTarget::Section(index),
            ));
            quality_children.push(ReportTreeNode::leaf(
                "R-square adjusted",
                ReportTreeTarget::Section(index),
            ));
        }
        if let Some(index) = take_section(sections, &mut used, "Construct reliability and validity")
        {
            quality_children.push(ReportTreeNode::leaf(
                "Construct reliability and validity",
                ReportTreeTarget::Section(index),
            ));
        }
        let mut discriminant = Vec::new();
        if let Some(index) = take_section(sections, &mut used, "Fornell-Larcker criterion") {
            discriminant.push(ReportTreeNode::leaf(
                "Fornell-Larcker criterion",
                ReportTreeTarget::Section(index),
            ));
        }
        if let Some(index) =
            take_section_prefix(sections, &mut used, "Heterotrait-monotrait ratio (HTMT)")
        {
            discriminant.push(ReportTreeNode::leaf(
                "Heterotrait-monotrait ratio (HTMT) - Matrix",
                ReportTreeTarget::Section(index),
            ));
        }
        if !discriminant.is_empty() {
            quality_children.push(ReportTreeNode::group("Discriminant validity", discriminant));
        }
        let mut collinearity = Vec::new();
        if let Some(index) = take_section(
            sections,
            &mut used,
            "Collinearity statistics (VIF) - Inner model",
        ) {
            collinearity.push(ReportTreeNode::leaf(
                "Inner model",
                ReportTreeTarget::Section(index),
            ));
        }
        if let Some(index) = take_section(
            sections,
            &mut used,
            "Collinearity statistics (VIF) - Outer model",
        ) {
            collinearity.push(ReportTreeNode::leaf(
                "Outer model",
                ReportTreeTarget::Section(index),
            ));
        }
        if !collinearity.is_empty() {
            quality_children.push(ReportTreeNode::group(
                "Collinearity statistics (VIF)",
                collinearity,
            ));
        }
        if let Some(index) = take_section(sections, &mut used, "f-square") {
            quality_children.push(ReportTreeNode::leaf(
                "f-square",
                ReportTreeTarget::Section(index),
            ));
        }
        if let Some(index) = take_section(sections, &mut used, "Model fit") {
            quality_children.push(ReportTreeNode::leaf(
                "Model fit",
                ReportTreeTarget::Section(index),
            ));
        }
        if let Some(index) = take_section(sections, &mut used, "Model selection criteria") {
            quality_children.push(ReportTreeNode::leaf(
                "Model selection criteria",
                ReportTreeTarget::Section(index),
            ));
        }
        if !quality_children.is_empty() {
            nodes.push(ReportTreeNode::group("Quality criteria", quality_children));
        }
    } else if file == "bootstrap.json" {
        let mut final_children = Vec::new();
        for (title, label) in [
            ("Path coefficients", "Path coefficients"),
            ("Specific indirect effects", "Specific indirect effects"),
            ("Total indirect effects", "Total indirect effects"),
            ("Total effects", "Total effects"),
            ("Intercepts", "Intercepts"),
            ("Confidence intervals", "Confidence intervals"),
            (
                "Confidence intervals bias corrected",
                "Confidence intervals bias corrected",
            ),
            ("Interaction coefficient", "Interaction coefficient"),
            ("Outer loadings", "Outer loadings"),
            ("Outer weights", "Outer weights"),
            ("Conditional direct effects", "Conditional direct effects"),
            (
                "Conditional indirect effects",
                "Conditional indirect effects",
            ),
        ] {
            if let Some(index) = take_section(sections, &mut used, title) {
                final_children.push(ReportTreeNode::leaf(
                    label,
                    ReportTreeTarget::Section(index),
                ));
            }
        }
        if !final_children.is_empty() {
            nodes.push(ReportTreeNode::group("Final results", final_children));
        }
        let mut quality_children = Vec::new();
        for (title, label) in [
            ("R-square", "R-square"),
            ("R-square adjusted", "R-square adjusted"),
            ("f-square", "f-square"),
            (
                "Construct reliability and validity (bootstrapping)",
                "Construct reliability and validity",
            ),
            (
                "Heterotrait-monotrait ratio (HTMT) (bootstrapping)",
                "Heterotrait-monotrait ratio (HTMT)",
            ),
        ] {
            if let Some(index) = take_section(sections, &mut used, title) {
                quality_children.push(ReportTreeNode::leaf(
                    label,
                    ReportTreeTarget::Section(index),
                ));
            }
        }
        for prefix in [
            "Cronbach's alpha (bootstrapping)",
            "Composite reliability (rho_a) (bootstrapping)",
            "Composite reliability (rho_c) (bootstrapping)",
            "Average variance extracted (AVE) (bootstrapping)",
        ] {
            if let Some(index) = take_section_prefix(sections, &mut used, prefix) {
                quality_children.push(ReportTreeNode::leaf(
                    prefix,
                    ReportTreeTarget::Section(index),
                ));
            }
        }
        if !quality_children.is_empty() {
            nodes.push(ReportTreeNode::group("Quality criteria", quality_children));
        }
    } else if file == "predict.json" {
        let mut mv_children = Vec::new();
        for prefix in [
            "PLSpredict MV summary",
            "PLSpredict MV MAPE summary",
            "PLSpredict predictions",
            "PLSpredict MV error histogram",
        ] {
            if let Some(index) = take_section_prefix(sections, &mut used, prefix) {
                mv_children.push(ReportTreeNode::leaf(
                    sections[index].title.clone(),
                    ReportTreeTarget::Section(index),
                ));
            }
        }
        if !mv_children.is_empty() {
            nodes.push(ReportTreeNode::group("PLSpredict MV summary", mv_children));
        }
        let mut lv_children = Vec::new();
        for prefix in [
            "PLSpredict LV summary",
            "PLSpredict LV predictions",
            "PLSpredict LV error histogram",
        ] {
            if let Some(index) = take_section_prefix(sections, &mut used, prefix) {
                lv_children.push(ReportTreeNode::leaf(
                    sections[index].title.clone(),
                    ReportTreeTarget::Section(index),
                ));
            }
        }
        if !lv_children.is_empty() {
            nodes.push(ReportTreeNode::group("PLSpredict LV summary", lv_children));
        }
        if let Some(index) = sections
            .iter()
            .position(|section| section.title.contains("PLSpredict Setting"))
        {
            used[index] = true;
            nodes.push(ReportTreeNode::group(
                "Final results",
                vec![ReportTreeNode::leaf(
                    "Setting",
                    ReportTreeTarget::Section(index),
                )],
            ));
        }
    } else if file == "cvpat.json" {
        let mut summary_children = Vec::new();
        for (index, section) in sections.iter().enumerate() {
            if section.title.contains("CVPAT LV summary")
                || section.title.contains("CVPAT loss by construct")
            {
                used[index] = true;
                let label = section
                    .title
                    .split(" · ")
                    .nth(1)
                    .unwrap_or(section.title.as_str())
                    .to_string();
                summary_children.push(ReportTreeNode::leaf(
                    label,
                    ReportTreeTarget::Section(index),
                ));
            }
        }
        if !summary_children.is_empty() {
            nodes.push(ReportTreeNode::group("CVPAT LV summary", summary_children));
        }
    } else {
        let mut final_children = Vec::new();
        let mut quality_children = Vec::new();
        for (index, section) in sections.iter().enumerate() {
            used[index] = true;
            let lower = section.title.to_lowercase();
            let is_quality = lower.contains("q²")
                || lower.contains("q2")
                || lower.contains("rmse")
                || lower.contains("mae")
                || lower.contains("loss")
                || lower.contains("model fit")
                || lower.contains("algorithm");
            if is_quality {
                quality_children.push(ReportTreeNode::leaf(
                    section.title.clone(),
                    ReportTreeTarget::Section(index),
                ));
            } else {
                final_children.push(ReportTreeNode::leaf(
                    section.title.clone(),
                    ReportTreeTarget::Section(index),
                ));
            }
        }
        if !final_children.is_empty() {
            nodes.push(ReportTreeNode::group("Final results", final_children));
        }
        if !quality_children.is_empty() {
            nodes.push(ReportTreeNode::group("Quality criteria", quality_children));
        }
    }
    let mut other_children = Vec::new();
    for (index, section) in sections.iter().enumerate() {
        if !used[index] {
            other_children.push(ReportTreeNode::leaf(
                section.title.clone(),
                ReportTreeTarget::Section(index),
            ));
        }
    }
    if !other_children.is_empty() {
        nodes.push(ReportTreeNode::group("Other results", other_children));
    }
    nodes.push(ReportTreeNode::group(
        "Algorithm",
        vec![
            ReportTreeNode::leaf("Setup", ReportTreeTarget::AlgorithmSetup),
            ReportTreeNode::leaf("Stop criteria", ReportTreeTarget::AlgorithmStop),
        ],
    ));
    nodes
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn sample_sections() -> Vec<ReportSection> {
        vec![
            ReportSection::new(
                "Data <&>",
                &["Name", "Value"],
                vec![
                    vec!["alpha".to_string(), "1".to_string()],
                    vec!["be<ta".to_string(), "2 & 3".to_string()],
                ],
            )
            .with_note("A <note> & \"quoted\""),
            ReportSection::new("Empty", &["A", "B"], Vec::new()),
        ]
    }

    fn temp_path(extension: &str) -> std::path::PathBuf {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let number = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "sembery-report-{}-{number}.{extension}",
            std::process::id()
        ))
    }

    #[test]
    fn format_number_handles_non_finite() {
        assert_eq!(format_number(f64::NAN), "n/a");
        assert_eq!(format_number(f64::INFINITY), "n/a");
        assert_eq!(format_number(f64::NEG_INFINITY), "n/a");
        assert_eq!(format_number(1.5), "1.500");
        assert_eq!(format_number(-0.0001), "0.000");
    }

    #[test]
    fn renders_html_markdown_and_csv() {
        let title = "Report <Test> & Co";
        let sections = sample_sections();

        let html = render_html(title, &sections);
        assert!(html.contains("<title>Report &lt;Test&gt; &amp; Co</title>"));
        assert!(html.contains("<h1>Report &lt;Test&gt; &amp; Co</h1>"));
        assert!(html.contains("<section class=\"card\">"));
        assert!(html.contains("<table"));
        assert!(html.contains("Data &lt;&amp;&gt;"));
        assert!(html.contains("A &lt;note&gt; &amp; &quot;quoted&quot;"));
        assert!(html.contains("No data."));
        assert!(html.contains("Generated by Sembery"));

        let markdown = render_markdown(title, &sections);
        assert!(markdown.starts_with("# Report <Test> & Co\n\n"));
        assert!(markdown.contains("## Data <&>\n\n"));
        assert!(markdown.contains("_A <note> & \"quoted\"_\n\n"));
        assert!(markdown.contains("| Name | Value |\n"));
        assert!(markdown.contains("| --- | --- |\n"));
        assert!(markdown.contains("| be<ta | 2 & 3 |\n"));
        assert!(markdown.contains("_No data._"));

        let csv = render_csv(&sections);
        assert!(csv.contains("Data <&>,,"));
        assert!(csv.contains("Name,Value"));
        assert!(csv.contains("be<ta,2 & 3"));
    }

    #[test]
    fn sections_from_json_builds_tables_and_skips_scores() {
        let value = serde_json::json!({
            "n": 3,
            "mean": 1.5,
            "items": [{"a": 1.0, "b": "x"}, {"a": 2.0, "b": "y"}],
            "scores": [[1.0, 2.0]],
            "note": "hi"
        });
        let sections = sections_from_json("import", &value);

        assert!(
            sections
                .iter()
                .all(|section| !section.title.contains("Scores")),
            "{sections:?}"
        );
        let summary = sections
            .iter()
            .find(|section| section.title == "import: Summary")
            .expect("summary section");
        assert_eq!(summary.headers, vec!["Field", "Value"]);
        assert!(
            summary
                .rows
                .contains(&vec!["n".to_string(), "3".to_string()])
        );
        assert!(
            summary
                .rows
                .contains(&vec!["mean".to_string(), "1.5".to_string()])
        );
        assert!(
            summary
                .rows
                .contains(&vec!["note".to_string(), "hi".to_string()])
        );

        let items = sections
            .iter()
            .find(|section| section.title == "import: Items")
            .expect("items section");
        assert_eq!(items.headers, vec!["a", "b"]);
        assert_eq!(
            items.rows,
            vec![
                vec!["1.000".to_string(), "x".to_string()],
                vec!["2.000".to_string(), "y".to_string()],
            ]
        );
    }

    #[test]
    fn sections_from_json_handles_top_level_shapes() {
        let matrix = serde_json::json!([[1.0, 2.0], [3.0, 4.0]]);
        let sections = sections_from_json("m", &matrix);
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].title, "m");
        assert_eq!(sections[0].headers, vec!["#", "C1", "C2"]);
        assert_eq!(sections[0].rows[0], vec!["1", "1.000", "2.000"]);

        let scalar = serde_json::json!(42);
        let sections = sections_from_json("answer", &scalar);
        assert_eq!(
            sections[0].rows,
            vec![vec!["answer".to_string(), "42".to_string()]]
        );

        let empty = serde_json::json!({});
        let sections = sections_from_json("nothing", &empty);
        assert_eq!(sections[0].title, "nothing");
        assert_eq!(
            sections[0].rows,
            vec![vec!["(empty)".to_string(), String::new()]]
        );
    }

    #[test]
    fn sections_from_pls_builds_core_tables() {
        use pls_core::Mode;
        use pls_core::metrics::ConstructMetrics;

        let metric = |name: &str, ave: f64| ConstructMetrics {
            name: name.to_string(),
            mode: Mode::A,
            alpha: 0.8,
            rho_a: 0.79,
            rho_c: 0.87,
            ave,
        };
        let result = pls_core::algorithm::PlsResult {
            construct_names: vec!["X".to_string(), "Y".to_string()],
            indicator_names: vec!["x1".to_string(), "x2".to_string(), "y1".to_string()],
            weights: vec![vec![0.5, 0.6], vec![0.7]],
            loadings: vec![vec![0.8, 0.9], vec![0.85]],
            scores: Vec::new(),
            path_matrix: vec![vec![0.0, 0.4], vec![0.0, 0.0]],
            total_effects: vec![vec![0.0, 0.4], vec![0.0, 0.0]],
            r2: vec![0.0, 0.16],
            r2_adjusted: vec![0.0, 0.15],
            iterations: 12,
            converged: true,
            outer_vif: vec![vec![1.1, 1.2], vec![1.0]],
            inner_vif: vec![vec![], vec![1.4]],
            inner_vif_predictors: vec![vec![], vec!["X".to_string()]],
            metrics: vec![metric("X", 0.64), metric("Y", 0.72)],
            htmt: vec![vec![1.0, 0.5], vec![0.5, 1.0]],
            fornell_larcker: vec![vec![0.8, 0.4], vec![0.4, 0.85]],
            cross_loadings: vec![vec![0.8, 0.3], vec![0.9, 0.2], vec![0.1, 0.85]],
            f2: vec![pls_core::algorithm::EffectSize {
                from: "X".into(),
                to: "Y".into(),
                f2: 0.12,
            }],
            srmr: 0.04,
            model_fit: pls_core::algorithm::ModelFitIndices {
                srmr: 0.045,
                srmr_saturated: 0.04,
                d_uls: 0.01,
                d_g: 0.02,
                chi_square: 5.0,
                df: 2,
                nfi: 0.9,
                ..Default::default()
            },
        };

        let sections = sections_from_pls("Quarterly model", &result);
        let titles: Vec<&str> = sections
            .iter()
            .map(|section| section.title.as_str())
            .collect();
        assert_eq!(
            titles,
            vec![
                "Model fit",
                "Construct reliability and validity",
                "Path coefficients",
                "Fornell-Larcker criterion",
                "Heterotrait-monotrait ratio (HTMT) - Matrix",
                "Collinearity statistics (VIF) - Inner model",
                "Collinearity statistics (VIF) - Outer model",
                "f-square",
                "Outer weights and loadings",
                "Cross-loadings",
            ]
        );

        let model_fit = &sections[0];
        assert_eq!(
            model_fit.note.as_deref(),
            Some("SRMR: 0.045; converged: true; iterations: 12")
        );

        let validity = &sections[1];
        assert_eq!(
            validity.rows[0],
            vec![
                "X", "A", "0.800", "0.790", "0.870", "0.640", "0.000", "0.000"
            ]
        );

        let paths = &sections[2];
        assert_eq!(paths.rows, vec![vec!["X", "Y", "0.400", "0.000", "0.400"]]);

        let inner_vif = &sections[5];
        assert_eq!(inner_vif.rows, vec![vec!["X", "Y", "1.400"]]);
        assert_eq!(
            inner_vif.tone(0, 2),
            Some(crate::report::ThresholdTone::Good)
        );
        let outer_vif = &sections[6];
        assert!(outer_vif.rows.contains(&vec![
            "X".to_string(),
            "x1".to_string(),
            "1.100".to_string()
        ]));
        let f2 = &sections[7];
        assert_eq!(f2.rows, vec![vec!["X", "Y", "0.120"]]);
        assert_eq!(f2.tone(0, 2), Some(crate::report::ThresholdTone::Attention));

        let outer = &sections[8];
        assert!(outer.rows.contains(&vec![
            "X".to_string(),
            "x1".to_string(),
            "0.500".to_string(),
            "0.800".to_string()
        ]));
        assert!(outer.rows.contains(&vec![
            "Y".to_string(),
            "y1".to_string(),
            "0.700".to_string(),
            "0.850".to_string()
        ]));

        // Nested SmartPLS results tree maps every section into Graphical /
        // Final results / Quality criteria with sub-groups / Algorithm.
        let tree = report_tree("results.json", true, &sections);
        let labels: Vec<&str> = tree.iter().map(|node| node.label.as_str()).collect();
        assert_eq!(
            labels,
            vec![
                "Graphical output",
                "Final results",
                "Quality criteria",
                "Algorithm"
            ]
        );
        assert_eq!(tree[0].target, Some(ReportTreeTarget::Graphical));
        let final_labels: Vec<&str> = tree[1]
            .children
            .iter()
            .map(|node| node.label.as_str())
            .collect();
        assert!(final_labels.contains(&"Path coefficients"));
        assert!(final_labels.contains(&"Outer weights and loadings"));
        let quality = &tree[2];
        assert!(quality.children.iter().any(|node| node.label == "R-square"));
        let discriminant = quality
            .children
            .iter()
            .find(|node| node.label == "Discriminant validity")
            .unwrap();
        assert!(
            discriminant
                .children
                .iter()
                .any(|node| node.label == "Heterotrait-monotrait ratio (HTMT) - Matrix")
        );
        let collinearity = quality
            .children
            .iter()
            .find(|node| node.label == "Collinearity statistics (VIF)")
            .unwrap();
        assert_eq!(
            collinearity
                .children
                .iter()
                .map(|node| node.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Inner model", "Outer model"]
        );
        assert!(matches!(
            tree[3].children[0].target,
            Some(ReportTreeTarget::AlgorithmSetup)
        ));
        assert!(matches!(
            tree[3].children[1].target,
            Some(ReportTreeTarget::AlgorithmStop)
        ));
    }

    #[test]
    fn dedicated_predict_cvpat_ipma_sections_carry_tables_and_tones() {
        let predict = serde_json::json!({
            "folds": 10, "repetitions": 10, "prediction_type": "earliest_antecedents",
            "indicators": [{
                "construct": "B", "indicator": "y1",
                "rmse": 0.4, "mae": 0.3, "q2_predict": 0.2,
                "mape": 12.0, "lm_rmse": 0.5, "lm_mae": 0.35, "lm_mape": 14.0,
                "ia_rmse": 0.45, "ia_mae": 0.32, "ia_mape": 15.0
            }]
        });
        let sections = sections_from_predict("PLSpredict", &predict);
        let setting = sections
            .iter()
            .find(|section| section.title.contains("PLSpredict Setting"))
            .unwrap();
        assert!(
            setting
                .rows
                .iter()
                .any(|row| row[0] == "Prediction type" && row[1] == "Earliest antecedents")
        );
        let table = sections
            .iter()
            .find(|section| section.title.contains("PLSpredict MV summary"))
            .unwrap();
        assert_eq!(table.rows[0][0], "y1");
        assert_eq!(table.rows[0][5], "12.000");
        assert_eq!(table.tone(0, 2), Some(ThresholdTone::Good));
        assert_eq!(table.tone(0, 3), Some(ThresholdTone::Good));
        assert_eq!(table.tone(0, 4), Some(ThresholdTone::Good));
        assert_eq!(table.tone(0, 5), Some(ThresholdTone::Good));
        assert!(table.headers.contains(&"MAPE".to_string()));
        let mape = sections
            .iter()
            .find(|section| section.title.contains("MV MAPE summary"))
            .unwrap();
        assert_eq!(mape.rows[0], vec!["y1", "B", "12.000", "14.000", "15.000"]);

        let cvpat = serde_json::json!({
            "folds": 10, "repetitions": 10,
            "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05,
            "t": -2.1, "df": 39, "p_value": 0.02,
            "constructs": [{"construct": "B", "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05}]
        });
        let sections = sections_from_cvpat("CVPAT", &cvpat);
        assert!(sections[0].title.contains("CVPAT LV summary"));
        assert!(
            sections[0]
                .rows
                .iter()
                .any(|row| row[0] == "p value" && row[1] == "0.020")
        );
        let table = sections
            .iter()
            .find(|section| section.title.contains("by construct"))
            .unwrap();
        assert_eq!(table.rows.last().unwrap()[0], "Overall");
        assert_eq!(table.tone(0, 3), Some(ThresholdTone::Good));

        let ipma = serde_json::json!({
            "target": "CUSL",
            "performance_scale": "indicator theoretical scales (0-100)",
            "points": [{"construct": "CUSA", "importance": 0.4, "performance": 60.0}],
            "indicators": [{"construct": "CUSA", "indicator": "cusa", "importance": 0.4, "performance": 55.0}]
        });
        let sections = sections_from_ipma("IPMA", &ipma);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].rows[0], vec!["CUSA", "0.400", "60.000"]);
        assert_eq!(
            sections[0].note.as_deref(),
            Some("indicator theoretical scales (0-100)")
        );
        assert_eq!(sections[1].rows[0], vec!["CUSA", "cusa", "0.400", "55.000"]);
    }

    #[test]
    fn vif_and_f2_threshold_tones_match_smartpls_boundaries() {
        use ThresholdTone::{Attention, Good, Poor};

        assert_eq!(vif_tone(f64::NAN), None);
        assert_eq!(vif_tone(1.0), Some(Good));
        assert_eq!(vif_tone(3.0), Some(Good));
        assert_eq!(vif_tone(3.000_001), Some(Attention));
        assert_eq!(vif_tone(5.0), Some(Attention));
        assert_eq!(vif_tone(5.000_001), Some(Poor));
        assert_eq!(vif_tone(f64::INFINITY), Some(Poor));

        assert_eq!(f2_tone(f64::NAN), None);
        assert_eq!(f2_tone(-0.1), Some(Poor));
        assert_eq!(f2_tone(0.019_999), Some(Poor));
        assert_eq!(f2_tone(0.02), Some(Attention));
        assert_eq!(f2_tone(0.149_999), Some(Attention));
        assert_eq!(f2_tone(0.15), Some(Good));
        assert_eq!(f2_tone(0.35), Some(Good));
    }

    fn vif_f2_result() -> pls_core::algorithm::PlsResult {
        use pls_core::Mode;
        use pls_core::metrics::ConstructMetrics;

        let metric = |name: &str| ConstructMetrics {
            name: name.to_string(),
            mode: Mode::A,
            alpha: 0.82,
            rho_a: 0.83,
            rho_c: 0.88,
            ave: 0.64,
        };
        pls_core::algorithm::PlsResult {
            construct_names: vec![
                "A".to_string(),
                "B".to_string(),
                "C".to_string(),
                "D".to_string(),
            ],
            indicator_names: vec![
                "a1".to_string(),
                "a2".to_string(),
                "a3".to_string(),
                "a4".to_string(),
                "b1".to_string(),
                "c1".to_string(),
                "d1".to_string(),
            ],
            weights: vec![vec![0.4, 0.5, 0.6, 0.7], vec![0.8], vec![0.9], vec![1.0]],
            loadings: vec![vec![0.8, 0.75, 0.7, 0.65], vec![0.85], vec![0.9], vec![1.0]],
            scores: Vec::new(),
            path_matrix: vec![
                vec![0.0, 0.3, 0.2, 0.0],
                vec![0.0, 0.0, 0.4, 0.0],
                vec![0.0, 0.0, 0.0, 0.0],
                vec![0.0, 0.0, 0.1, 0.0],
            ],
            total_effects: vec![
                vec![0.0, 0.3, 0.34, 0.0],
                vec![0.0, 0.0, 0.4, 0.0],
                vec![0.0, 0.0, 0.0, 0.0],
                vec![0.0, 0.0, 0.1, 0.0],
            ],
            r2: vec![0.0, 0.09, 0.41, 0.0],
            r2_adjusted: vec![0.0, 0.08, 0.39, 0.0],
            iterations: 10,
            converged: true,
            outer_vif: vec![
                vec![2.2, 4.5, 5.5, f64::INFINITY],
                vec![1.0],
                vec![1.0],
                vec![1.0],
            ],
            inner_vif: vec![vec![], vec![1.0], vec![2.5, 4.0, 6.0], vec![]],
            inner_vif_predictors: vec![
                vec![],
                vec!["A".to_string()],
                vec!["A".to_string(), "B".to_string(), "D".to_string()],
                vec![],
            ],
            metrics: vec![metric("A"), metric("B"), metric("C"), metric("D")],
            htmt: vec![
                vec![1.0, 0.4, 0.5, 0.3],
                vec![0.4, 1.0, 0.6, 0.2],
                vec![0.5, 0.6, 1.0, 0.4],
                vec![0.3, 0.2, 0.4, 1.0],
            ],
            fornell_larcker: vec![
                vec![0.8, 0.3, 0.2, 0.1],
                vec![0.3, 0.8, 0.4, 0.2],
                vec![0.2, 0.4, 0.8, 0.3],
                vec![0.1, 0.2, 0.3, 0.8],
            ],
            cross_loadings: vec![vec![0.4; 4]; 7],
            f2: vec![
                pls_core::algorithm::EffectSize {
                    from: "A".into(),
                    to: "C".into(),
                    f2: 0.019,
                },
                pls_core::algorithm::EffectSize {
                    from: "B".into(),
                    to: "C".into(),
                    f2: 0.02,
                },
                pls_core::algorithm::EffectSize {
                    from: "D".into(),
                    to: "C".into(),
                    f2: 0.15,
                },
                pls_core::algorithm::EffectSize {
                    from: "A".into(),
                    to: "B".into(),
                    f2: 0.5,
                },
            ],
            srmr: 0.04,
            model_fit: pls_core::algorithm::ModelFitIndices::default(),
        }
    }

    #[test]
    fn sections_from_pls_expose_vif_and_f2_rows_with_threshold_tones() {
        use ThresholdTone::{Attention, Good, Poor};

        let sections = sections_from_pls("Model", &vif_f2_result());
        let find = |title: &str| {
            sections
                .iter()
                .find(|section| section.title == title)
                .unwrap_or_else(|| panic!("missing section {title}"))
        };

        let inner = find("Collinearity statistics (VIF) - Inner model");
        assert_eq!(
            inner.headers,
            vec!["Predictor", "Endogenous construct", "VIF"]
        );
        assert_eq!(
            inner.rows,
            vec![
                vec!["A".to_string(), "B".to_string(), "1.000".to_string()],
                vec!["A".to_string(), "C".to_string(), "2.500".to_string()],
                vec!["B".to_string(), "C".to_string(), "4.000".to_string()],
                vec!["D".to_string(), "C".to_string(), "6.000".to_string()],
            ]
        );
        assert_eq!(inner.tone(0, 2), Some(Good));
        assert_eq!(inner.tone(1, 2), Some(Good));
        assert_eq!(inner.tone(2, 2), Some(Attention));
        assert_eq!(inner.tone(3, 2), Some(Poor));

        let outer = find("Collinearity statistics (VIF) - Outer model");
        assert_eq!(outer.headers, vec!["Construct", "Indicator", "VIF"]);
        assert_eq!(outer.rows[0], vec!["A", "a1", "2.200"]);
        assert_eq!(outer.rows[1], vec!["A", "a2", "4.500"]);
        assert_eq!(outer.rows[2], vec!["A", "a3", "5.500"]);
        assert_eq!(outer.rows[3], vec!["A", "a4", "n/a"]);
        assert_eq!(outer.tone(0, 2), Some(Good));
        assert_eq!(outer.tone(1, 2), Some(Attention));
        assert_eq!(outer.tone(2, 2), Some(Poor));
        assert_eq!(outer.tone(3, 2), Some(Poor));
        assert_eq!(outer.rows[4], vec!["B", "b1", "1.000"]);
        assert_eq!(outer.rows[6], vec!["D", "d1", "1.000"]);

        let f2 = find("f-square");
        assert_eq!(f2.headers, vec!["Predictor", "Endogenous construct", "f²"]);
        assert_eq!(
            f2.rows,
            vec![
                vec!["A".to_string(), "C".to_string(), "0.019".to_string()],
                vec!["B".to_string(), "C".to_string(), "0.020".to_string()],
                vec!["D".to_string(), "C".to_string(), "0.150".to_string()],
                vec!["A".to_string(), "B".to_string(), "0.500".to_string()],
            ]
        );
        assert_eq!(f2.tone(0, 2), Some(Poor));
        assert_eq!(f2.tone(1, 2), Some(Attention));
        assert_eq!(f2.tone(2, 2), Some(Good));
        assert_eq!(f2.tone(3, 2), Some(Good));
    }

    #[test]
    fn inner_vif_labels_fall_back_to_path_matrix_when_predictor_names_missing() {
        let mut result = vif_f2_result();
        result.inner_vif_predictors = vec![vec![], vec![], vec![], vec![]];
        let sections = sections_from_pls("Model", &result);
        let inner = sections
            .iter()
            .find(|section| section.title == "Collinearity statistics (VIF) - Inner model")
            .unwrap();
        assert_eq!(
            inner.rows,
            vec![
                vec!["A".to_string(), "B".to_string(), "1.000".to_string()],
                vec!["A".to_string(), "C".to_string(), "2.500".to_string()],
                vec!["B".to_string(), "C".to_string(), "4.000".to_string()],
                vec!["D".to_string(), "C".to_string(), "6.000".to_string()],
            ]
        );
    }

    #[test]
    fn report_exports_carry_vif_and_f2_rows_and_html_threshold_tones() {
        let result = vif_f2_result();
        let sections = sections_from_pls("Model", &result);

        let html = render_html("Model report", &sections);
        assert!(html.contains("<h2>Collinearity statistics (VIF) - Inner model</h2>"));
        assert!(html.contains("<h2>Collinearity statistics (VIF) - Outer model</h2>"));
        assert!(html.contains("<h2>f-square</h2>"));
        assert!(html.contains("<td class=\"tone-good\">2.500</td>"));
        assert!(html.contains("<td class=\"tone-attention\">4.000</td>"));
        assert!(html.contains("<td class=\"tone-poor\">6.000</td>"));
        assert!(html.contains("<td class=\"tone-poor\">n/a</td>"));
        assert!(html.contains("<td class=\"tone-poor\">0.019</td>"));
        assert!(html.contains("<td class=\"tone-attention\">0.020</td>"));
        assert!(html.contains("<td class=\"tone-good\">0.150</td>"));

        let markdown = render_markdown("Model report", &sections);
        assert!(markdown.contains("## Collinearity statistics (VIF) - Inner model"));
        assert!(markdown.contains("| D | C | 6.000 |"));
        assert!(markdown.contains("## f-square"));
        assert!(markdown.contains("| A | C | 0.019 |"));
    }

    #[test]
    fn write_xlsx_and_docx_round_trip() {
        let sections = sample_sections();

        let xlsx_path = temp_path("xlsx");
        write_xlsx(&xlsx_path, "Quarterly <Report>", &sections).unwrap();
        let bytes = std::fs::read(&xlsx_path).unwrap();
        assert!(!bytes.is_empty());
        assert!(bytes.starts_with(b"PK"));
        let _ = std::fs::remove_file(&xlsx_path);

        let docx_path = temp_path("docx");
        write_docx(&docx_path, "Quarterly <Report>", &sections).unwrap();
        let file = std::fs::File::open(&docx_path).unwrap();
        let mut archive = zip::ZipArchive::new(file).unwrap();
        let mut document = String::new();
        archive
            .by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut document)
            .unwrap();
        assert!(document.contains("Quarterly &lt;Report&gt;"));
        assert!(document.contains("be&lt;ta"));
        assert!(archive.by_name("[Content_Types].xml").is_ok());
        drop(archive);
        let _ = std::fs::remove_file(&docx_path);
    }

    #[test]
    fn bootstrap_predict_cvpat_new_sections_and_trees_are_rendered() {
        let summary = serde_json::json!({
            "estimate": 0.4, "mean": 0.41, "se": 0.05, "bias": 0.01,
            "ci_low": 0.30, "ci_high": 0.50,
            "percentile_low": 0.31, "percentile_high": 0.51,
            "bias_corrected_low": 0.29, "bias_corrected_high": 0.49,
            "t": 8.0, "p": 0.001
        });
        let bootstrap = serde_json::json!({
            "samples": 100, "successful": 100, "level": 0.95,
            "paths": [{"from": "A", "to": "B", "direct": summary, "indirect": summary, "total": summary}],
            "loadings": [],
            "intercepts": [{"construct": "B", "indicator": "b1", "summary": summary}],
            "f2": [{"from": "A", "to": "B", "summary": summary}],
            "conditional_effects": [{"from": "A", "moderator": "M", "to": "B", "moderator_value": 1.0, "slope": summary}],
            "interaction": {"from": "A", "moderator": "M", "to": "B", "summary": summary}
        });
        let sections = sections_from_bootstrap("Bootstrap", &bootstrap);
        let titles: Vec<&str> = sections
            .iter()
            .map(|section| section.title.as_str())
            .collect();
        assert!(titles.contains(&"Confidence intervals"));
        assert!(titles.contains(&"Confidence intervals bias corrected"));
        assert!(titles.contains(&"Intercepts"));
        assert!(titles.contains(&"f-square"));
        assert!(titles.contains(&"Conditional direct effects"));
        assert!(titles.contains(&"Interaction coefficient"));
        let ci = sections
            .iter()
            .find(|section| section.title == "Confidence intervals")
            .unwrap();
        assert_eq!(ci.rows[0], vec!["A -> B", "0.310", "0.510"]);
        let bc = sections
            .iter()
            .find(|section| section.title == "Confidence intervals bias corrected")
            .unwrap();
        assert_eq!(bc.rows[0], vec!["A -> B", "0.290", "0.490"]);
        let tree = report_tree("bootstrap.json", true, &sections);
        let labels: Vec<&str> = tree
            .iter()
            .flat_map(|node| {
                std::iter::once(node.label.as_str())
                    .chain(node.children.iter().map(|c| c.label.as_str()))
            })
            .collect();
        assert!(labels.contains(&"Confidence intervals"));
        assert!(labels.contains(&"Confidence intervals bias corrected"));
        assert!(labels.contains(&"Intercepts"));
        assert!(labels.contains(&"f-square"));

        let predict = serde_json::json!({
            "folds": 5, "repetitions": 2,
            "indicators": [{"construct": "B", "indicator": "b1", "rmse": 0.4, "mae": 0.3, "q2_predict": 0.2, "mape": 12.0, "lm_rmse": 0.5, "lm_mae": 0.35, "lm_mape": 14.0, "ia_rmse": 0.45, "ia_mae": 0.32, "ia_mape": 15.0}],
            "lv_summary": [{"construct": "B", "rmse": 0.3, "mae": 0.25, "q2_predict": 0.3, "lm_rmse": 0.4, "lm_mae": 0.3, "ia_rmse": 0.35, "ia_mae": 0.28}],
            "observations": [{"construct": "B", "indicator": "b1", "observation": 0, "observed": 1.0, "predicted": 0.9, "error": 0.1, "lm_predicted": 0.8, "lm_error": 0.2, "ia_predicted": 0.85, "ia_error": 0.15}],
            "lv_observations": [{"construct": "B", "observation": 0, "observed": 0.5, "predicted": 0.4, "error": 0.1, "lm_error": 0.2, "ia_error": 0.15}]
        });
        let sections = sections_from_predict("Predict", &predict);
        let titles: Vec<&str> = sections
            .iter()
            .map(|section| section.title.as_str())
            .collect();
        assert!(
            titles
                .iter()
                .any(|title| title.contains("PLSpredict MV summary"))
        );
        assert!(
            titles
                .iter()
                .any(|title| title.contains("PLSpredict LV summary"))
        );
        assert!(
            titles
                .iter()
                .any(|title| title.contains("predictions (observations)"))
        );
        assert!(
            titles
                .iter()
                .any(|title| title.contains("MV error histogram"))
        );
        assert!(
            titles
                .iter()
                .any(|title| title.contains("LV error histogram"))
        );
        let mv = sections
            .iter()
            .find(|s| s.title == "PLSpredict MV summary (PLS-SEM vs. LM and IA)")
            .unwrap();
        assert_eq!(mv.rows[0][9], "0.450");
        assert_eq!(mv.tone(0, 3), Some(ThresholdTone::Good));
        assert!(titles.iter().any(|title| title.contains("MV MAPE summary")));
        let mape_tree = report_tree("predict.json", false, &sections);
        assert!(mape_tree.iter().any(|node| {
            node.label == "PLSpredict MV summary"
                && node
                    .children
                    .iter()
                    .any(|child| child.label.contains("MV MAPE summary"))
        }));
        let histogram = sections
            .iter()
            .find(|s| s.title.contains("MV error histogram"))
            .unwrap();
        let total_bins: usize = histogram
            .rows
            .iter()
            .map(|row| row[2].parse::<usize>().unwrap())
            .sum();
        assert_eq!(total_bins, 1);
        let tree = report_tree("predict.json", false, &sections);
        let group_labels: Vec<&str> = tree.iter().map(|node| node.label.as_str()).collect();
        assert!(group_labels.contains(&"PLSpredict MV summary"));
        assert!(group_labels.contains(&"PLSpredict LV summary"));

        let cvpat = serde_json::json!({
            "folds": 5, "repetitions": 2,
            "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05, "t": -2.0, "df": 9, "p_value": 0.02,
            "constructs": [{"construct": "B", "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05}],
            "comparisons": [
                {"benchmark": "PLS-SEM vs. Indicator average (IA)", "model_loss": 0.2, "benchmark_loss": 0.24, "difference": -0.04, "t": -1.8, "df": 9, "p_value": 0.03,
                 "constructs": [{"construct": "B", "model_loss": 0.2, "benchmark_loss": 0.24, "difference": -0.04}]},
                {"benchmark": "PLS-SEM vs. Linear model (LM)", "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05, "t": -2.0, "df": 9, "p_value": 0.02,
                 "constructs": [{"construct": "B", "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05}]}
            ]
        });
        let sections = sections_from_cvpat("CVPAT", &cvpat);
        assert!(
            sections
                .iter()
                .any(|s| s.title.contains("Indicator average (IA)"))
        );
        assert!(
            sections
                .iter()
                .any(|s| s.title.contains("Linear model (LM)"))
        );
        let tree = report_tree("cvpat.json", false, &sections);
        assert!(tree.iter().any(|node| node.label == "CVPAT LV summary"));

        let ipma = serde_json::json!({
            "target": "CUSL",
            "performance_scale": "indicator theoretical scales (0-100)",
            "target_performance": 71.5,
            "points": [{"construct": "CUSA", "importance": 0.4, "performance": 60.0}],
            "indicators": [{"construct": "CUSA", "indicator": "cusa", "importance": 0.2, "performance": 55.0}],
            "outer_weights": [{"construct": "CUSA", "indicator": "cusa", "standardized_weight": 0.5, "rescaled_weight": 0.6}]
        });
        let sections = sections_from_ipma("IPMA", &ipma);
        assert_eq!(sections.len(), 3);
        let weights = sections
            .iter()
            .find(|section| section.title.contains("rescaled outer weights"))
            .unwrap();
        assert_eq!(weights.rows[0], vec!["CUSA", "cusa", "0.500", "0.600"]);
        assert!(sections[0].note.as_deref().unwrap().contains("71.500"));
    }

    #[test]
    fn nca_report_renders_effect_summary_and_bottleneck_table_nn() {
        let nca = serde_json::json!({
            "cause": "CUSA", "outcome": "CUSL", "ceiling_type": "ce-fdh",
            "effect_size": 0.42, "p_value": 0.03,
            "bottleneck": [
                {"outcome_percent": 0.0, "outcome_value": 1.0, "required": null, "count": 0, "percentile": 0.0},
                {"outcome_percent": 10.0, "outcome_value": 1.4, "required": 2.0, "count": 1, "percentile": 20.0}
            ]
        });
        let sections = sections_from_nca("NCA", &nca);
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].title, "NCA · NCA effect summary");
        assert!(
            sections[0]
                .rows
                .iter()
                .any(|row| row[0] == "Effect size" && row[1] == "0.420")
        );
        let table = &sections[1];
        assert_eq!(table.title, "NCA · NCA bottleneck table");
        assert_eq!(table.rows[0][2], "NN");
        assert_eq!(table.rows[1][2], "2.000");
        assert_eq!(table.rows[1][3], "1");
        assert_eq!(table.rows[1][4], "20.000");
        let legacy = serde_json::json!({
            "cause": "CUSA", "outcome": "CUSL", "effect_size": 0.4, "p_value": null
        });
        let legacy_sections = sections_from_nca("NCA", &legacy);
        assert_eq!(legacy_sections[1].rows.len(), 0);
        // Legacy JSON keeps the original five-row summary shape.
        assert_eq!(legacy_sections[0].rows.len(), 5);
        assert!(legacy_sections[0].note.is_none());

        let wave8 = serde_json::json!({
            "cause": "CUSA", "outcome": "CUSL", "ceiling_type": "cr-fdh",
            "effect_size": 0.42, "p_value": 0.03,
            "observations_above_ceiling": 3, "accuracy": 62.5,
            "cr_fdh_slope": 0.760234, "cr_fdh_intercept": 0.426901,
            "condition_inefficiency": 24.615385,
            "outcome_inefficiency": 42.690058,
            "bottleneck": []
        });
        let sections = sections_from_nca("NCA", &wave8);
        for expected in [
            ("Observations above ceiling", "3"),
            ("Accuracy (%)", "62.500"),
            ("CR-FDH slope", "0.760"),
            ("CR-FDH intercept", "0.427"),
            ("Condition inefficiency (%)", "24.615"),
            ("Outcome inefficiency (%)", "42.690"),
        ] {
            assert!(
                sections[0]
                    .rows
                    .iter()
                    .any(|row| row[0] == expected.0 && row[1] == expected.1),
                "missing NCA diagnostic row {expected:?} in {:?}",
                sections[0].rows
            );
        }
        assert!(
            sections[0]
                .note
                .as_deref()
                .unwrap()
                .contains("normalised 0-1 scope")
        );
        // Present but null diagnostics (degenerate data) display n/a.
        let degenerate = serde_json::json!({
            "cause": "CUSA", "outcome": "CUSL", "effect_size": 0.0, "p_value": null,
            "observations_above_ceiling": null, "accuracy": null,
            "cr_fdh_slope": null, "cr_fdh_intercept": null,
            "condition_inefficiency": null, "outcome_inefficiency": null
        });
        let degenerate_sections = sections_from_nca("NCA", &degenerate);
        assert_eq!(degenerate_sections[0].rows.len(), 11);
        assert!(
            degenerate_sections[0]
                .rows
                .iter()
                .any(|row| row[0] == "Accuracy (%)" && row[1] == "n/a")
        );
    }

    #[test]
    fn legacy_predict_and_cvpat_json_without_new_fields_deserializes_as_direct() {
        use pls_core::resample::{CvpatResult, PredictResult, PredictionType};
        let predict_json = serde_json::json!({
            "folds": 10, "repetitions": 10,
            "indicators": [{"construct": "B", "indicator": "y1", "rmse": 0.4, "mae": 0.3, "q2_predict": 0.2, "lm_rmse": 0.5, "lm_mae": 0.35, "ia_rmse": 0.45, "ia_mae": 0.32}]
        });
        let predict: PredictResult = serde_json::from_value(predict_json.clone()).unwrap();
        assert_eq!(predict.prediction_type, PredictionType::DirectAntecedents);
        assert!(predict.indicators[0].mape.is_nan());
        assert!(predict.indicators[0].lm_mape.is_nan());
        assert!(predict.indicators[0].ia_mape.is_nan());
        let sections = sections_from_predict("PLSpredict", &predict_json);
        let setting = sections
            .iter()
            .find(|section| section.title.contains("PLSpredict Setting"))
            .unwrap();
        assert!(setting.rows.iter().any(
            |row| row[0] == "Prediction type" && row[1].contains("Direct antecedents (legacy")
        ));
        let mape = sections
            .iter()
            .find(|section| section.title.contains("MV MAPE summary"))
            .unwrap();
        assert_eq!(mape.rows[0][2], "n/a");

        let cvpat_json = serde_json::json!({
            "folds": 10, "repetitions": 10,
            "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05,
            "t": -2.1, "df": 39, "p_value": 0.02,
            "constructs": [{"construct": "B", "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05}]
        });
        let cvpat: CvpatResult = serde_json::from_value(cvpat_json).unwrap();
        assert_eq!(cvpat.prediction_type, PredictionType::DirectAntecedents);
        assert!(cvpat.comparisons.is_empty());
        let sections = sections_from_cvpat(
            "CVPAT",
            &serde_json::json!({
                "folds": 10, "repetitions": 10,
                "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05,
                "t": -2.1, "df": 39, "p_value": 0.02,
                "constructs": [{"construct": "B", "model_loss": 0.2, "benchmark_loss": 0.25, "difference": -0.05}]
            }),
        );
        assert!(sections[0].title.contains("CVPAT LV summary"));
    }

    #[test]
    fn legacy_pos_json_without_target_construct_deserializes() {
        use pls_core::pos::{PosCriterion, PosOptions, PosResult};
        let legacy = serde_json::json!({
            "construct_names": ["X", "Y"],
            "groups": [{
                "group": 1, "size": 2, "r2": [0.0, 0.5],
                "path_matrix": [[0.0, 0.5], [0.0, 0.0]], "objective": 0.5
            }],
            "assignment": [0, 0],
            "objective": 0.5,
            "criterion": "sum_of_r_squares",
            "repetitions": 1,
            "iterations": 1,
            "search_depth": 1000,
            "initial_separation": "random_assignment",
            "pre_segmentation": false
        });
        let parsed: PosResult = serde_json::from_value(legacy).unwrap();
        assert_eq!(parsed.target_construct, None);
        assert_eq!(parsed.criterion, PosCriterion::SumOfRSquares);
        assert_eq!(parsed.search_depth, 1000);

        let legacy_options = serde_json::json!({
            "groups": 2, "repetitions": 1, "max_iterations": 1, "seed": 1,
            "criterion": "sum_of_r_squares", "min_group_size": 0
        });
        let options: PosOptions = serde_json::from_value(legacy_options).unwrap();
        assert_eq!(options.target_construct, None);
        assert_eq!(options.search_depth, 1000);

        let target = serde_json::json!({
            "construct_names": ["X", "Y"],
            "groups": [{
                "group": 1, "size": 2, "r2": [0.0, 0.5],
                "path_matrix": [[0.0, 0.5], [0.0, 0.0]], "objective": 0.25
            }],
            "assignment": [0, 0],
            "objective": 0.25,
            "criterion": "target_construct_weighted_r_square",
            "target_construct": "Y",
            "repetitions": 1,
            "iterations": 1
        });
        let parsed_target: PosResult = serde_json::from_value(target).unwrap();
        assert_eq!(
            parsed_target.criterion,
            PosCriterion::TargetConstructWeightedRSquare
        );
        assert_eq!(parsed_target.target_construct.as_deref(), Some("Y"));
        assert_eq!(
            parsed_target.initial_separation,
            pls_core::pos::PosInitialSeparation::RandomAssignment
        );
    }

    #[test]
    fn legacy_serde_defaults_cover_bootstrap_nca_and_process_fields() {
        use pls_core::advanced::{NcaCeiling, NcaOptions, NcaResult};
        use pls_core::process::{ProcessOptions, ProcessResult};
        use pls_core::resample::{BootstrapOptions, ConfidenceMethod};

        let legacy_bootstrap = serde_json::json!({
            "samples": 100, "seed": 7, "level": 0.95
        });
        let bootstrap: BootstrapOptions = serde_json::from_value(legacy_bootstrap).unwrap();
        assert!(!bootstrap.bias_corrected);
        assert_eq!(bootstrap.confidence_method, ConfidenceMethod::Percentile);
        assert!(bootstrap.two_sided);
        let legacy_bc = serde_json::json!({
            "samples": 100, "seed": 7, "level": 0.95, "bias_corrected": true
        });
        let bootstrap_bc: BootstrapOptions = serde_json::from_value(legacy_bc).unwrap();
        assert_eq!(
            bootstrap_bc.effective_method(),
            ConfidenceMethod::BiasCorrected
        );

        let legacy_nca_options = serde_json::json!({
            "steps": 100, "permutations": 500, "seed": 42
        });
        let nca_options: NcaOptions = serde_json::from_value(legacy_nca_options).unwrap();
        assert_eq!(nca_options.bottleneck_steps, 10);
        assert_eq!(nca_options.ceiling, NcaCeiling::CeFdh);
        let legacy_nca_result = serde_json::json!({
            "cause": "CUSA", "outcome": "CUSL", "effect_size": 0.4,
            "p_value": null, "ceiling": []
        });
        let nca_result: NcaResult = serde_json::from_value(legacy_nca_result).unwrap();
        assert_eq!(nca_result.ceiling_type, NcaCeiling::CeFdh);
        assert!(nca_result.p_value.is_none());
        assert!(nca_result.bottleneck.is_empty());
        // Wave 8 NCA result fields default explicitly for legacy JSON.
        assert!(nca_result.observations_above_ceiling.is_none());
        assert!(nca_result.accuracy.is_nan());
        assert!(nca_result.cr_fdh_slope.is_nan());
        assert!(nca_result.cr_fdh_intercept.is_nan());
        assert!(nca_result.condition_inefficiency.is_nan());
        assert!(nca_result.outcome_inefficiency.is_nan());

        let legacy_process_options = serde_json::json!({
            "predictors": ["x"], "mediators": ["m"], "outcome": "y", "controls": [],
            "bootstrap_samples": 500, "seed": 42, "level": 0.95,
            "metric": "unstandardized", "consider_control_variables": true
        });
        let process_options: ProcessOptions =
            serde_json::from_value(legacy_process_options).unwrap();
        assert_eq!(
            process_options.confidence_method,
            ConfidenceMethod::Percentile
        );

        let equation = serde_json::json!({
            "outcome": "y", "predictors": ["x"], "coefficients": [],
            "r2": 0.5, "adjusted_r2": 0.4
        });
        let legacy_process_result = serde_json::json!({
            "outcome": "y", "predictors": ["x"], "mediators": ["m"], "controls": [],
            "metric": "unstandardized", "n": 10,
            "total_effect": equation.clone(), "mediator_equations": [],
            "outcome_equation": equation, "indirect_effects": [],
            "bootstrap_samples": 500, "successful": 500, "level": 0.95
        });
        let process_result: ProcessResult = serde_json::from_value(legacy_process_result).unwrap();
        assert_eq!(
            process_result.confidence_method,
            ConfidenceMethod::Percentile
        );
    }
}
