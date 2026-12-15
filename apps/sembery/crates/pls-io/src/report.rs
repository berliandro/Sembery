//! Report rendering and exports.

use std::io::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// One titled report table, optionally with a note above it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReportSection {
    pub title: String,
    pub note: Option<String>,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl ReportSection {
    /// Builds a section from a title, column headers, and string rows.
    pub fn new(title: impl Into<String>, headers: &[&str], rows: Vec<Vec<String>>) -> Self {
        Self {
            title: title.into(),
            note: None,
            headers: headers.iter().map(|header| (*header).to_string()).collect(),
            rows,
        }
    }

    /// Attaches a note shown above the table.
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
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

/// Builds the core PLS result sections (Model, Paths, Fornell-Larcker, HTMT, Weights and loadings, Summary with SRMR/iterations/converged).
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

    let model_note = format!(
        "SRMR: {}; converged: {}; iterations: {}",
        format_number(result.srmr),
        result.converged,
        result.iterations
    );
    let model_fit = ReportSection::new(
        "Model fit",
        &["Field", "Value"],
        vec![
            vec!["SRMR".to_string(), format_number(result.srmr)],
            vec!["Converged".to_string(), result.converged.to_string()],
            vec!["Iterations".to_string(), result.iterations.to_string()],
        ],
    )
    .with_note(model_note);

    let validity_rows: Vec<Vec<String>> = result
        .metrics
        .iter()
        .enumerate()
        .map(|(index, metric)| {
            vec![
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
            ]
        })
        .collect();
    let validity = ReportSection::new(
        "Validity and reliability",
        &[
            "Construct",
            "Mode",
            "Cronbach alpha",
            "rho_A",
            "rho_C",
            "AVE",
            "R2",
        ],
        validity_rows,
    );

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
    let htmt = matrix_section("HTMT", &result.construct_names, &result.htmt);

    let mut outer_rows: Vec<Vec<String>> = Vec::new();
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
        }
        offset += block.len();
    }
    let outer = ReportSection::new(
        "Outer weights and loadings",
        &["Construct", "Indicator", "Weight", "Loading"],
        outer_rows,
    );

    vec![model_fit, validity, paths, fornell_larcker, htmt, outer]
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
            for row in &section.rows {
                out.push_str("<tr>");
                for cell in row {
                    out.push_str(&format!("<td>{}</td>", escape_html(cell)));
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
            iterations: 12,
            converged: true,
            outer_vif: Vec::new(),
            inner_vif: Vec::new(),
            metrics: vec![metric("X", 0.64), metric("Y", 0.72)],
            htmt: vec![vec![1.0, 0.5], vec![0.5, 1.0]],
            fornell_larcker: vec![vec![0.8, 0.4], vec![0.4, 0.85]],
            cross_loadings: Vec::new(),
            f2: Vec::new(),
            srmr: 0.04,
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
                "Validity and reliability",
                "Path coefficients",
                "Fornell-Larcker criterion",
                "HTMT",
                "Outer weights and loadings",
            ]
        );

        let model_fit = &sections[0];
        assert_eq!(
            model_fit.note.as_deref(),
            Some("SRMR: 0.040; converged: true; iterations: 12")
        );

        let validity = &sections[1];
        assert_eq!(
            validity.rows[0],
            vec!["X", "A", "0.800", "0.790", "0.870", "0.640", "0.000"]
        );

        let paths = &sections[2];
        assert_eq!(paths.rows, vec![vec!["X", "Y", "0.400", "0.000", "0.400"]]);

        let outer = &sections[5];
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
}
