//! Data import formats (CSV, Excel, SPSS) and missing-value strategies.

use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use arrow_array::array::{
    BooleanArray, Float32Array, Float64Array, Int8Array, Int16Array, Int32Array, Int64Array,
    LargeStringArray, StringArray, UInt8Array, UInt16Array, UInt32Array, UInt64Array,
};
use arrow_array::{Array as _, ArrayRef};
use pls_core::{Dataset, PlsError};

use crate::parse_cell;

/// Cooperative cancellation check for data loading (pls-io is a separate crate
/// from pls-core's crate-private helper).
pub(crate) fn check_cancel(cancel: Option<&AtomicBool>) -> pls_core::Result<()> {
    if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
        Err(PlsError::Cancelled)
    } else {
        Ok(())
    }
}

/// Chunk size for cooperative text decoding and delimiter scanning.
const CANCEL_TEXT_CHUNK: usize = 4096;

/// Validates and copies UTF-8 bytes into a String in bounded chunks, checking
/// cancellation between chunks. Returns `Ok(None)` when the bytes are not
/// valid UTF-8 (matrix probing treats non-UTF-8 input as raw data);
/// cancellation is always propagated as `Err(PlsError::Cancelled)`.
fn decode_utf8_with_cancel(
    bytes: &[u8],
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Option<String>> {
    check_cancel(cancel)?;
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    if bytes.is_empty() {
        return Ok(Some(String::new()));
    }
    let mut out = String::with_capacity(bytes.len());
    let mut position = 0_usize;
    while position < bytes.len() {
        check_cancel(cancel)?;
        let chunk_end = (position + CANCEL_TEXT_CHUNK).min(bytes.len());
        let mut end = chunk_end;
        loop {
            match std::str::from_utf8(&bytes[position..end]) {
                Ok(text) => {
                    out.push_str(text);
                    position = end;
                    break;
                }
                Err(error) => {
                    // A multi-byte character may straddle the chunk boundary;
                    // extend by at most three bytes before declaring invalid.
                    if error.error_len().is_none() && end < bytes.len() && end < chunk_end + 3 {
                        end += 1;
                        continue;
                    }
                    return Ok(None);
                }
            }
        }
    }
    Ok(Some(out))
}

fn matrix_cholesky_with_cancel(
    correlation: &[Vec<f64>],
    cancel: Option<&AtomicBool>,
    message: &str,
) -> pls_core::Result<Vec<Vec<f64>>> {
    match pls_core::linalg::cholesky_with_cancel(correlation, cancel)? {
        Some(factor) => Ok(factor),
        None => Err(PlsError::Data(message.to_string())),
    }
}

/// How missing values in an imported dataset are handled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissingStrategy {
    /// Keep missing values untreated (stored as NaN and skipped by
    /// available-case calculations).
    None,
    /// Replace each missing value with its column mean (SmartPLS default label:
    /// Mean replacement).
    #[default]
    MeanReplacement,
    /// Drop every row that contains a missing value.
    CasewiseDeletion,
    /// Use all available observations on a pairwise basis (available-case).
    PairwiseDeletion,
}

impl MissingStrategy {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::MeanReplacement => "Mean replacement",
            Self::CasewiseDeletion => "Casewise deletion",
            Self::PairwiseDeletion => "Pairwise deletion",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text
            .trim()
            .to_lowercase()
            .replace(['-', '_', ' '], "")
            .as_str()
        {
            "none" | "no" | "untreated" => Some(Self::None),
            "mean" | "meanreplacement" | "meanvalue" => Some(Self::MeanReplacement),
            "casewise" | "casewisedeletion" | "listwise" => Some(Self::CasewiseDeletion),
            "pairwise" | "pairwisedeletion" | "availablecase" => Some(Self::PairwiseDeletion),
            _ => None,
        }
    }
}

/// Measurement scale type of an indicator, matching the SmartPLS data setup
/// dialog (`Metric`, `Ordinal`, `Categorical`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScaleType {
    #[default]
    Metric,
    Ordinal,
    Categorical,
}

impl ScaleType {
    pub const ALL: [Self; 3] = [Self::Metric, Self::Ordinal, Self::Categorical];

    pub fn label(self) -> &'static str {
        match self {
            Self::Metric => "Metric",
            Self::Ordinal => "Ordinal",
            Self::Categorical => "Categorical",
        }
    }

    /// Short type code shown in the Indicators statistics table (`MET`, `ORD`,
    /// `CAT`), as in SmartPLS.
    pub fn code(self) -> &'static str {
        match self {
            Self::Metric => "MET",
            Self::Ordinal => "ORD",
            Self::Categorical => "CAT",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text
            .trim()
            .to_ascii_lowercase()
            .replace(['-', '_', ' '], "")
            .as_str()
        {
            "metric" | "met" | "scale" => Some(Self::Metric),
            "ordinal" | "ord" => Some(Self::Ordinal),
            "categorical" | "cat" | "nominal" => Some(Self::Categorical),
            _ => None,
        }
    }
}

/// Per-indicator scale metadata persisted in the project (scale type and
/// theoretical scale minimum/maximum).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IndicatorSettings {
    #[serde(default)]
    pub scale_type: ScaleType,
    #[serde(default)]
    pub scale_min: Option<f64>,
    #[serde(default)]
    pub scale_max: Option<f64>,
}

impl IndicatorSettings {
    pub fn new(scale_type: ScaleType, scale_min: Option<f64>, scale_max: Option<f64>) -> Self {
        Self {
            scale_type,
            scale_min,
            scale_max,
        }
    }
}

/// Text encoding used when reading delimited text files.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextEncoding {
    #[default]
    Utf8,
    Windows1252,
    Latin1,
}

impl TextEncoding {
    pub const ALL: [Self; 3] = [Self::Utf8, Self::Windows1252, Self::Latin1];

    pub fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Windows1252 => "Windows-1252",
            Self::Latin1 => "Latin-1",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::Utf8 => "utf-8",
            Self::Windows1252 => "windows-1252",
            Self::Latin1 => "latin-1",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "" | "utf8" | "utf-8" | "utf-8-bom" => Some(Self::Utf8),
            "windows1252" | "windows-1252" | "cp1252" | "win1252" => Some(Self::Windows1252),
            "latin1" | "latin-1" | "iso-8859-1" | "iso88591" => Some(Self::Latin1),
            _ => None,
        }
    }

    /// Decodes raw bytes from a text file into a UTF-8 string.
    pub fn decode(self, bytes: &[u8]) -> pls_core::Result<String> {
        self.decode_with_cancel(bytes, None)
    }

    /// Cooperative-cancellable variant of [`Self::decode`]: UTF-8 bytes are
    /// validated and copied in bounded chunks and Windows-1252/Latin-1
    /// conversion checks cancellation per chunk. Active results are identical
    /// to the legacy wrapper; cancellation returns `PlsError::Cancelled`.
    pub fn decode_with_cancel(
        self,
        bytes: &[u8],
        cancel: Option<&AtomicBool>,
    ) -> pls_core::Result<String> {
        check_cancel(cancel)?;
        match self {
            Self::Utf8 => match decode_utf8_with_cancel(bytes, cancel)? {
                Some(text) => Ok(text),
                None => Err(PlsError::Data(
                    "file is not valid UTF-8; choose Windows-1252 or Latin-1 encoding".into(),
                )),
            },
            Self::Windows1252 => {
                let mut text = String::with_capacity(bytes.len());
                for chunk in bytes.chunks(CANCEL_TEXT_CHUNK) {
                    check_cancel(cancel)?;
                    text.extend(chunk.iter().map(|&byte| windows1252_char(byte)));
                }
                Ok(text)
            }
            Self::Latin1 => {
                let mut text = String::with_capacity(bytes.len());
                for chunk in bytes.chunks(CANCEL_TEXT_CHUNK) {
                    check_cancel(cancel)?;
                    text.extend(chunk.iter().map(|&byte| byte as char));
                }
                Ok(text)
            }
        }
    }
}

fn windows1252_char(byte: u8) -> char {
    const HIGH: [char; 32] = [
        '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}',
        '\u{017D}', '\u{008F}', '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}',
        '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}',
        '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
    ];
    match byte {
        0x80..=0x9F => HIGH[(byte - 0x80) as usize],
        other => other as char,
    }
}

/// Options describing how a data file should be parsed and prepared.
#[derive(Clone, Debug, Default)]
pub struct ImportOptions {
    pub delimiter: Option<u8>,
    pub missing_strategy: MissingStrategy,
    /// Optional custom missing value marker (for example `-99`).
    pub missing_marker: Option<String>,
    /// Decimal separator: `Some('.')` or `Some(',')`; `None` keeps the legacy
    /// auto behaviour (tries comma-to-dot conversion).
    pub decimal_separator: Option<char>,
    /// Optional CSV escape character (for example `\` or `"`).
    pub escape: Option<u8>,
    /// Encoding of delimited text files (defaults to UTF-8).
    pub encoding: TextEncoding,
}

fn is_missing_marker(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed.is_empty()
        || trimmed == "."
        || trimmed.eq_ignore_ascii_case("na")
        || trimmed.eq_ignore_ascii_case("nan")
}

fn is_missing_with(value: &str, marker: Option<&str>) -> bool {
    if is_missing_marker(value) {
        return true;
    }
    match marker {
        Some(marker) if !marker.trim().is_empty() => value.trim() == marker.trim(),
        _ => false,
    }
}

fn parse_cell_checked(
    value: &str,
    marker: Option<&str>,
    decimal_separator: Option<char>,
) -> std::result::Result<Option<f64>, ()> {
    if is_missing_with(value, marker) {
        return Ok(None);
    }
    let trimmed = value.trim();
    let normalized = match decimal_separator {
        Some('.') => trimmed.replace(',', ""),
        Some(',') => trimmed.replace('.', "").replace(',', "."),
        _ => trimmed.replace(',', "."),
    };
    normalized
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .map(Some)
        .ok_or(())
}

fn parse_cell_with(
    value: &str,
    marker: Option<&str>,
    decimal_separator: Option<char>,
) -> Option<f64> {
    parse_cell_checked(value, marker, decimal_separator)
        .ok()
        .flatten()
}

/// One column in the pre-import preview table (raw cells before missing-value
/// treatment is applied).
#[derive(Clone, Debug, PartialEq)]
pub struct ColumnPreview {
    pub name: String,
    pub missing: usize,
    pub observed_min: Option<f64>,
    pub observed_max: Option<f64>,
}

/// Pre-import summary of a data file: number of cases and per-indicator
/// missing counts and observed range (SmartPLS import dialog `Cases` /
/// `Missing` totals and per-indicator `Missing` / observed range).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataPreview {
    pub cases: usize,
    pub columns: Vec<ColumnPreview>,
}

impl DataPreview {
    pub fn missing_total(&self) -> usize {
        self.columns.iter().map(|column| column.missing).sum()
    }

    pub fn column(&self, name: &str) -> Option<&ColumnPreview> {
        self.columns.iter().find(|column| column.name == name)
    }

    pub fn names(&self) -> Vec<String> {
        self.columns
            .iter()
            .map(|column| column.name.clone())
            .collect()
    }
}

/// Builds a preview from raw parsed cells (`None` = missing).
pub fn preview_from_rows(headers: &[String], rows: &[Vec<Option<f64>>]) -> DataPreview {
    let columns = headers
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let mut missing = 0usize;
            let mut min = f64::INFINITY;
            let mut max = f64::NEG_INFINITY;
            let mut any = false;
            for row in rows {
                match row.get(index).copied().flatten() {
                    Some(value) if value.is_finite() => {
                        any = true;
                        min = min.min(value);
                        max = max.max(value);
                    }
                    _ => missing += 1,
                }
            }
            ColumnPreview {
                name: name.clone(),
                missing,
                observed_min: any.then_some(min),
                observed_max: any.then_some(max),
            }
        })
        .collect();
    DataPreview {
        cases: rows.len(),
        columns,
    }
}

/// Builds a preview from an already-read dataset, treating non-finite cells
/// as missing.
pub fn preview_from_dataset(dataset: &Dataset) -> DataPreview {
    let mut columns = Vec::with_capacity(dataset.n_vars());
    for (index, name) in dataset.columns.iter().enumerate() {
        let mut missing = 0usize;
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        let mut any = false;
        for row in &dataset.rows {
            match row.get(index).copied() {
                Some(value) if value.is_finite() => {
                    any = true;
                    min = min.min(value);
                    max = max.max(value);
                }
                _ => missing += 1,
            }
        }
        columns.push(ColumnPreview {
            name: name.clone(),
            missing,
            observed_min: any.then_some(min),
            observed_max: any.then_some(max),
        });
    }
    DataPreview {
        cases: dataset.n_obs(),
        columns,
    }
}

/// Inspects a data file without applying a missing-value strategy, returning
/// cases, total missing count and per-column missing/observed range for the
/// import setup dialog.
pub fn preview_data_with_options(
    path: &Path,
    options: &ImportOptions,
) -> pls_core::Result<DataPreview> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(extension.as_str(), "csv" | "txt" | "tsv" | "") {
        if let Some(dataset) = try_read_matrix_file(path)? {
            return Ok(preview_from_dataset(&dataset));
        }
        let delimiter = match extension.as_str() {
            "tsv" => options.delimiter.unwrap_or(b'\t'),
            _ => match options.delimiter {
                Some(delimiter) => delimiter,
                None => detect_delimiter(path)?,
            },
        };
        let (headers, rows) = read_csv_raw(
            path,
            delimiter,
            options.missing_marker.as_deref(),
            options.decimal_separator,
            options.escape,
            options.encoding,
        )?;
        return Ok(preview_from_rows(&headers, &rows));
    }
    let marker = options.missing_marker.as_deref();
    let dataset = match extension.as_str() {
        "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" => {
            read_excel_with_options(path, None, MissingStrategy::None, marker)?
        }
        "sav" | "zsav" => read_spss_with(path, MissingStrategy::None)?,
        _ => {
            return Err(PlsError::Data(format!(
                "{}: unsupported data format",
                path.display()
            )));
        }
    };
    Ok(preview_from_dataset(&dataset))
}

/// Applies a missing-value strategy to raw cells (`None` = missing) and
/// builds the final dataset.
#[allow(dead_code)]
fn finalize_dataset(
    headers: Vec<String>,
    rows: Vec<Vec<Option<f64>>>,
    strategy: MissingStrategy,
) -> pls_core::Result<Dataset> {
    finalize_dataset_with_cancel(headers, rows, strategy, None)
}

fn finalize_dataset_with_cancel(
    headers: Vec<String>,
    rows: Vec<Vec<Option<f64>>>,
    strategy: MissingStrategy,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Dataset> {
    check_cancel(cancel)?;
    if headers.is_empty() || rows.is_empty() {
        return Err(PlsError::EmptyDataset);
    }
    for (index, row) in rows.iter().enumerate() {
        if index % 4096 == 0 {
            check_cancel(cancel)?;
        }
        if row.len() != headers.len() {
            return Err(PlsError::RaggedRow(index, row.len(), headers.len()));
        }
    }

    let mut means = Vec::with_capacity(headers.len());
    for (index, header) in headers.iter().enumerate() {
        check_cancel(cancel)?;
        let mut sum = 0.0;
        let mut count = 0_usize;
        for (row_index, row) in rows.iter().enumerate() {
            if row_index % 4096 == 0 {
                check_cancel(cancel)?;
            }
            if let Some(value) = row[index] {
                sum += value;
                count += 1;
            }
        }
        if count == 0 {
            return Err(PlsError::Data(format!(
                "column {header} has no numeric values"
            )));
        }
        means.push(sum / count as f64);
    }

    let mut finalized = Vec::with_capacity(rows.len());
    match strategy {
        MissingStrategy::None | MissingStrategy::PairwiseDeletion => {
            for (row_index, row) in rows.iter().enumerate() {
                if row_index % 4096 == 0 {
                    check_cancel(cancel)?;
                }
                finalized.push(row.iter().map(|value| value.unwrap_or(f64::NAN)).collect());
            }
        }
        MissingStrategy::MeanReplacement => {
            for (row_index, row) in rows.iter().enumerate() {
                if row_index % 4096 == 0 {
                    check_cancel(cancel)?;
                }
                finalized.push(
                    row.iter()
                        .enumerate()
                        .map(|(index, value)| value.unwrap_or(means[index]))
                        .collect(),
                );
            }
        }
        MissingStrategy::CasewiseDeletion => {
            for (row_index, row) in rows.iter().enumerate() {
                if row_index % 4096 == 0 {
                    check_cancel(cancel)?;
                }
                if row.iter().all(Option::is_some) {
                    finalized.push(row.iter().map(|value| value.unwrap()).collect());
                }
            }
            if finalized.is_empty() {
                return Err(PlsError::Data(
                    "casewise deletion removed every observation".to_string(),
                ));
            }
        }
    }

    Dataset::new(headers, finalized)
}

/// Reads a numeric delimited-text file, applying `strategy` to missing cells.
pub fn read_csv_with(
    path: &Path,
    delimiter: u8,
    strategy: MissingStrategy,
) -> pls_core::Result<Dataset> {
    read_csv_with_options(path, delimiter, strategy, None, None)
}

type RawTable = (Vec<String>, Vec<Vec<Option<f64>>>);

/// Parses a delimited-text file into headers and raw optional cells (before
/// any missing-value strategy is applied). Non-numeric text produces a clear
/// column-scoped error.
#[allow(clippy::too_many_arguments)]
fn read_csv_raw(
    path: &Path,
    delimiter: u8,
    missing_marker: Option<&str>,
    decimal_separator: Option<char>,
    escape: Option<u8>,
    encoding: TextEncoding,
) -> pls_core::Result<RawTable> {
    read_csv_raw_with_cancel(
        path,
        delimiter,
        missing_marker,
        decimal_separator,
        escape,
        encoding,
        None,
    )
}

fn read_csv_raw_with_cancel(
    path: &Path,
    delimiter: u8,
    missing_marker: Option<&str>,
    decimal_separator: Option<char>,
    escape: Option<u8>,
    encoding: TextEncoding,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<RawTable> {
    check_cancel(cancel)?;
    let bytes = crate::read_file_bytes_with_cancel(path, cancel).map_err(|error| match error {
        PlsError::Io(error) => PlsError::Data(format!("{}: {error}", path.display())),
        other => other,
    })?;
    check_cancel(cancel)?;
    let text = encoding.decode_with_cancel(&bytes, cancel)?;
    check_cancel(cancel)?;
    let text = text.trim_start_matches('\u{feff}');
    let mut builder = csv::ReaderBuilder::new();
    builder.delimiter(delimiter).flexible(false).escape(escape);
    let mut reader = builder.from_reader(text.as_bytes());

    let headers: Vec<String> = reader
        .headers()
        .map_err(|error| PlsError::Data(error.to_string()))?
        .iter()
        .map(|header| header.trim().to_string())
        .collect();
    if headers.is_empty() {
        return Err(PlsError::EmptyDataset);
    }

    let mut rows: Vec<Vec<Option<f64>>> = Vec::new();
    for record in reader.records() {
        check_cancel(cancel)?;
        let record = record.map_err(|error| PlsError::Data(error.to_string()))?;
        if record.len() != headers.len() {
            return Err(PlsError::RaggedRow(rows.len(), record.len(), headers.len()));
        }
        let mut cells = Vec::with_capacity(headers.len());
        for (index, value) in record.iter().enumerate() {
            let parsed =
                parse_cell_checked(value, missing_marker, decimal_separator).map_err(|_| {
                    PlsError::Data(format!(
                        "column {}: non-numeric value {value:?}",
                        headers[index]
                    ))
                })?;
            cells.push(parsed);
        }
        rows.push(cells);
    }
    Ok((headers, rows))
}

/// Reads a numeric delimited-text file with custom missing marker and decimal
/// separator options.
pub fn read_csv_with_options(
    path: &Path,
    delimiter: u8,
    strategy: MissingStrategy,
    missing_marker: Option<&str>,
    decimal_separator: Option<char>,
) -> pls_core::Result<Dataset> {
    read_csv_with_full_options(
        path,
        delimiter,
        strategy,
        missing_marker,
        decimal_separator,
        None,
        TextEncoding::Utf8,
    )
}

/// Reads a numeric delimited-text file with the full set of import options
/// (missing marker, decimal separator, escape character and encoding).
#[allow(clippy::too_many_arguments)]
pub fn read_csv_with_full_options(
    path: &Path,
    delimiter: u8,
    strategy: MissingStrategy,
    missing_marker: Option<&str>,
    decimal_separator: Option<char>,
    escape: Option<u8>,
    encoding: TextEncoding,
) -> pls_core::Result<Dataset> {
    read_csv_with_full_options_with_cancel(
        path,
        delimiter,
        strategy,
        missing_marker,
        decimal_separator,
        escape,
        encoding,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
fn read_csv_with_full_options_with_cancel(
    path: &Path,
    delimiter: u8,
    strategy: MissingStrategy,
    missing_marker: Option<&str>,
    decimal_separator: Option<char>,
    escape: Option<u8>,
    encoding: TextEncoding,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Dataset> {
    let (headers, rows) = read_csv_raw_with_cancel(
        path,
        delimiter,
        missing_marker,
        decimal_separator,
        escape,
        encoding,
        cancel,
    )?;
    finalize_dataset_with_cancel(headers, rows, strategy, cancel)
}

/// Reads delimited numeric data from pasted text (clipboard). The first
/// non-empty line is the header row; delimiter is auto-detected unless
/// supplied (tab-separated Excel/Google Sheets, comma or semicolon CSV).
pub fn read_delimited_text(
    text: &str,
    delimiter: Option<u8>,
    strategy: MissingStrategy,
) -> pls_core::Result<Dataset> {
    read_delimited_text_with_cancel(text, delimiter, strategy, None)
}

/// Cooperative-cancellable variant of [`read_delimited_text`]: checks
/// cancellation while splitting text lines/records, parsing cells and
/// finalizing missing values. Legacy wrapper semantics are unchanged.
pub fn read_delimited_text_with_cancel(
    text: &str,
    delimiter: Option<u8>,
    strategy: MissingStrategy,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Dataset> {
    check_cancel(cancel)?;
    let cleaned = text.trim_start_matches('\u{feff}');
    let first_line = cleaned
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("");
    if first_line.trim().is_empty() {
        return Err(PlsError::EmptyDataset);
    }
    let delimiter = delimiter.unwrap_or_else(|| {
        let tabs = first_line.matches('\t').count();
        let semicolons = first_line.matches(';').count();
        let commas = first_line.matches(',').count();
        if tabs > 0 && tabs >= semicolons && tabs >= commas {
            b'\t'
        } else if semicolons > 0 && semicolons >= commas {
            b';'
        } else if commas > 0 {
            b','
        } else {
            b' '
        }
    });
    let mut headers: Vec<String>;
    let mut raw_rows: Vec<Vec<String>>;
    if delimiter == b' ' {
        let mut lines: Vec<&str> = Vec::new();
        for (index, line) in cleaned.lines().enumerate() {
            if index % 256 == 0 {
                check_cancel(cancel)?;
            }
            if !line.trim().is_empty() {
                lines.push(line);
            }
        }
        if lines.is_empty() {
            return Err(PlsError::EmptyDataset);
        }
        headers = lines[0]
            .split_whitespace()
            .map(|value| value.trim().to_string())
            .collect();
        raw_rows = Vec::with_capacity(lines.len().saturating_sub(1));
        for (index, line) in lines[1..].iter().enumerate() {
            if index % 256 == 0 {
                check_cancel(cancel)?;
            }
            raw_rows.push(line.split_whitespace().map(str::to_string).collect());
        }
    } else {
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(delimiter)
            .flexible(false)
            .has_headers(true)
            .from_reader(cleaned.as_bytes());
        headers = reader
            .headers()
            .map_err(|error| PlsError::Data(error.to_string()))?
            .iter()
            .map(|header| header.trim().to_string())
            .collect();
        if headers.is_empty() {
            return Err(PlsError::EmptyDataset);
        }
        raw_rows = Vec::new();
        for record in reader.records() {
            check_cancel(cancel)?;
            let record = record.map_err(|error| PlsError::Data(error.to_string()))?;
            raw_rows.push(record.iter().map(str::to_string).collect());
        }
    }
    if headers.is_empty() {
        return Err(PlsError::EmptyDataset);
    }
    // Drop trailing completely empty header columns (common when pasting from
    // spreadsheets).
    while headers.last().is_some_and(|name| name.is_empty()) {
        headers.pop();
    }
    let width = headers.len();
    let mut rows = Vec::with_capacity(raw_rows.len());
    for (index, raw) in raw_rows.iter().enumerate() {
        if index % 256 == 0 {
            check_cancel(cancel)?;
        }
        let mut cells: Vec<Option<f64>> = Vec::with_capacity(width);
        for column in 0..width {
            let value = raw.get(column).map(String::as_str).unwrap_or("");
            cells.push(parse_cell_with(value, None, None));
        }
        if raw.len() > width && raw[width..].iter().any(|cell| !cell.trim().is_empty()) {
            return Err(PlsError::RaggedRow(index, raw.len(), width));
        }
        rows.push(cells);
    }
    finalize_dataset_with_cancel(headers, rows, strategy, cancel)
}

/// Detects and reads a SmartPLS covariance/correlation matrix file
/// (`#mean`, `#stddev`, `#cases` columns) or an AMOS-style matrix file.
/// Returns `Ok(None)` when the file does not look like a matrix (raw data).
///
/// The returned dataset is a deterministic synthetic raw dataset whose sample
/// correlation/covariance matrix reproduces the imported matrix exactly (with
/// `#cases` rows), so all raw-data analyses work against the matrix data.
#[allow(clippy::needless_range_loop)]
pub fn try_read_matrix_file(path: &Path) -> pls_core::Result<Option<Dataset>> {
    try_read_matrix_file_with_cancel(path, None)
}

#[allow(clippy::needless_range_loop)]
fn try_read_matrix_file_with_cancel(
    path: &Path,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Option<Dataset>> {
    check_cancel(cancel)?;
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(extension.as_str(), "csv" | "txt" | "tsv" | "") {
        return Ok(None);
    }
    let bytes = crate::read_file_bytes_with_cancel(path, cancel).map_err(|error| match error {
        PlsError::Io(error) => PlsError::Data(format!("{}: {error}", path.display())),
        other => other,
    })?;
    check_cancel(cancel)?;
    let Some(text) = decode_utf8_with_cancel(&bytes, cancel)? else {
        // Non-UTF-8 text files are handled by the raw reader's encoding option.
        return Ok(None);
    };
    let mut lines: Vec<String> = Vec::new();
    for (index, line) in text.split('\n').enumerate() {
        if index % 256 == 0 {
            check_cancel(cancel)?;
        }
        let cleaned = line.trim().trim_start_matches('\u{feff}').to_string();
        if !cleaned.is_empty() {
            lines.push(cleaned);
        }
    }
    check_cancel(cancel)?;
    if lines.is_empty() {
        return Ok(None);
    }
    let first_lower = lines[0].to_lowercase();
    if first_lower.starts_with("sample size") || first_lower.starts_with("correlations") {
        return parse_amos_matrix_with_cancel(&lines, cancel).map(Some);
    }
    // Detect delimiter from the first line.
    let delimiter = {
        let counts = [
            (';', lines[0].matches(';').count()),
            (',', lines[0].matches(',').count()),
            ('\t', lines[0].matches('\t').count()),
        ];
        let best = counts
            .iter()
            .max_by_key(|(_, count)| *count)
            .copied()
            .unwrap_or((';', 0));
        if best.1 == 0 {
            return Ok(None);
        }
        best.0
    };
    let header: Vec<String> = lines[0]
        .split(delimiter)
        .map(|cell| cell.trim().to_string())
        .collect();
    let meta_lower: Vec<String> = header.iter().map(|cell| cell.to_lowercase()).collect();
    let has_cases = meta_lower.iter().any(|cell| cell == "#cases");
    if !has_cases {
        return Ok(None);
    }
    let cases_index = meta_lower.iter().position(|cell| cell == "#cases");
    let mean_index = meta_lower.iter().position(|cell| cell == "#mean");
    let stddev_index = meta_lower.iter().position(|cell| cell == "#stddev");
    // SmartPLS matrix files use column A for the row variable name and a
    // label in A1 (for example "cor" or "cov"); variable names are in
    // header columns B.. before the first #meta column.
    let first_meta = header
        .iter()
        .position(|cell| cell.starts_with('#'))
        .unwrap_or(header.len());
    let data_indices: Vec<usize> = (1..first_meta).collect();
    if data_indices.is_empty() {
        return Ok(None);
    }
    let indicator_names: Vec<String> = data_indices
        .iter()
        .map(|index| header[*index].clone())
        .collect();
    let mut rows: Vec<Vec<f64>> = Vec::new();
    let mut means: Vec<f64> = Vec::new();
    let mut stddevs: Vec<f64> = Vec::new();
    let mut cases: Option<usize> = None;
    let meta_cell = |cells: &[&str], index: Option<usize>| -> Option<f64> {
        index
            .and_then(|index| cells.get(index).copied())
            .and_then(|cell| parse_cell_with(cell, Some("#cases"), None))
    };
    for (line_index, line) in lines.iter().skip(1).enumerate() {
        if line_index % 256 == 0 {
            check_cancel(cancel)?;
        }
        let cells: Vec<&str> = line.split(delimiter).map(str::trim).collect();
        if cells.len() < first_meta {
            return Err(PlsError::Data(format!(
                "matrix row has {} values, expected at least {}",
                cells.len(),
                first_meta
            )));
        }
        let mut row = Vec::with_capacity(data_indices.len());
        for index in &data_indices {
            let cell = cells
                .get(*index)
                .ok_or_else(|| PlsError::Data("matrix row too short".into()))?;
            row.push(
                parse_cell_with(cell, Some("#cases"), None).ok_or_else(|| {
                    PlsError::Data(format!("matrix value {cell:?} is not numeric"))
                })?,
            );
        }
        if stddev_index.is_some() {
            stddevs.push(meta_cell(&cells, stddev_index).unwrap_or(f64::NAN));
        }
        if mean_index.is_some() {
            means.push(meta_cell(&cells, mean_index).unwrap_or(0.0));
        }
        if let Some(value) = meta_cell(&cells, cases_index) {
            cases = Some(value.round() as usize);
        }
        rows.push(row);
    }
    if rows.len() != indicator_names.len() {
        return Err(PlsError::Data(format!(
            "matrix has {} rows but {} columns",
            rows.len(),
            indicator_names.len()
        )));
    }
    let n = cases.unwrap_or(0);
    if n < 2 {
        return Err(PlsError::Data(
            "matrix import requires a #cases value of at least 2".into(),
        ));
    }
    let p = indicator_names.len();
    let mut matrix = vec![vec![0.0; p]; p];
    for (i, row) in rows.iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            matrix[i][j] = *value;
        }
    }
    // Symmetrize small file asymmetry.
    for i in 0..p {
        check_cancel(cancel)?;
        for j in (i + 1)..p {
            let average = 0.5 * (matrix[i][j] + matrix[j][i]);
            matrix[i][j] = average;
            matrix[j][i] = average;
        }
    }
    let diagonal_one = (0..p).all(|i| (matrix[i][i] - 1.0).abs() < 1e-6);
    let has_stddev = stddev_index.is_some() && stddevs.iter().all(|v| v.is_finite() && *v > 0.0);
    let is_correlation = diagonal_one || has_stddev;
    let mut correlation = matrix.clone();
    let mut final_stddev = vec![1.0; p];
    if is_correlation {
        if has_stddev {
            final_stddev = stddevs.clone();
        } else if matrix
            .iter()
            .enumerate()
            .any(|(i, row)| (row[i] - 1.0).abs() > 1e-6)
        {
            return Err(PlsError::Data(
                "correlation matrix requires #stddev values".into(),
            ));
        }
        if !diagonal_one {
            // Correlation values supplied with stddev; normalize diagonal to 1.
            for i in 0..p {
                let diag = matrix[i][i];
                if diag <= 0.0 {
                    return Err(PlsError::Data(
                        "correlation matrix diagonal must be positive".into(),
                    ));
                }
                for j in 0..p {
                    correlation[i][j] = matrix[i][j] / (diag * matrix[j][j]).sqrt();
                }
            }
        }
        if !has_stddev {
            // Correlation only without stddev: use unit stddev.
            final_stddev = vec![1.0; p];
        }
    } else {
        // Covariance matrix: derive standard deviations from the diagonal.
        for i in 0..p {
            if matrix[i][i] <= 0.0 {
                return Err(PlsError::Data(
                    "covariance matrix diagonal must be positive".into(),
                ));
            }
            final_stddev[i] = matrix[i][i].sqrt();
        }
        for i in 0..p {
            for j in 0..p {
                correlation[i][j] = matrix[i][j] / (final_stddev[i] * final_stddev[j]);
            }
        }
    }
    if means.len() != p {
        means = vec![0.0; p];
    }
    if stddevs.len() != p {
        final_stddev = vec![1.0; p];
        if !is_correlation {
            for i in 0..p {
                final_stddev[i] = matrix[i][i].sqrt();
            }
        }
    }
    check_cancel(cancel)?;
    let cholesky = matrix_cholesky_with_cancel(
        &correlation,
        cancel,
        "matrix is not positive definite; SmartPLS requires a positive-definite matrix",
    )?;
    check_cancel(cancel)?;
    if n <= p {
        return Err(PlsError::Data(format!(
            "matrix has {p} variables but only {n} cases; cases must exceed variables"
        )));
    }
    // Deterministic orthonormal Helmert basis (n rows, p columns) scaled to
    // sample variance 1, then transformed by the Cholesky factor so the
    // synthetic raw data have the exact input correlation matrix.
    let scale = ((n as f64 - 1.0) / n as f64).sqrt();
    let _ = scale;
    let mut basis = vec![vec![0.0; p]; n];
    for column in 0..p {
        check_cancel(cancel)?;
        let index = column + 1;
        let norm = ((index * (index + 1)) as f64).sqrt();
        for row in 0..=index {
            let raw = if row < index { 1.0 } else { -(index as f64) };
            basis[row][column] = raw / norm * (n as f64 - 1.0).sqrt();
        }
    }
    // Ensure each Helmert column has mean zero (it does) and sum of squares n-1.
    let mut synthetic_rows = vec![vec![0.0; p]; n];
    for row in 0..n {
        if row % 1024 == 0 {
            check_cancel(cancel)?;
        }
        for column in 0..p {
            let z: f64 = (0..=column)
                .map(|k| basis[row][k] * cholesky[column][k])
                .sum();
            synthetic_rows[row][column] = means[column] + final_stddev[column] * z;
        }
    }
    // Remove numerical drift in column means.
    for column in 0..p {
        check_cancel(cancel)?;
        let mean = pls_core::linalg::mean(
            &synthetic_rows
                .iter()
                .map(|row| row[column])
                .collect::<Vec<_>>(),
        );
        for (row_index, row) in synthetic_rows.iter_mut().enumerate() {
            if row_index % 1024 == 0 {
                check_cancel(cancel)?;
            }
            row[column] -= mean - means[column];
        }
    }
    check_cancel(cancel)?;
    Dataset::new(indicator_names, synthetic_rows).map(Some)
}

#[allow(clippy::needless_range_loop)]
fn parse_amos_matrix_with_cancel(
    lines: &[String],
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Dataset> {
    check_cancel(cancel)?;
    // AMOS text format:
    // Sample Size
    // <n>
    // Correlations | Covariances
    // <variable names>
    // <variable name> <values...>
    let mut index = 0usize;
    let mut cases: Option<usize> = None;
    while index < lines.len() {
        check_cancel(cancel)?;
        let lower = lines[index].to_lowercase();
        if lower.starts_with("sample size") {
            if let Some(next) = lines.get(index + 1) {
                cases = next.trim().parse::<usize>().ok();
            }
            index += 2;
            continue;
        }
        if lower.starts_with("correlations") || lower.starts_with("covariances") {
            index += 1;
            break;
        }
        index += 1;
    }
    let n = cases.ok_or_else(|| PlsError::Data("AMOS matrix missing Sample Size".into()))?;
    let header_line = lines
        .get(index)
        .ok_or_else(|| PlsError::Data("AMOS matrix missing variable names".into()))?;
    let names: Vec<String> = header_line
        .split_whitespace()
        .map(|value| value.to_string())
        .collect();
    if names.is_empty() {
        return Err(PlsError::Data("AMOS matrix has no variables".into()));
    }
    let p = names.len();
    let mut matrix = vec![vec![0.0; p]; p];
    for i in 0..p {
        check_cancel(cancel)?;
        let line = lines
            .get(index + 1 + i)
            .ok_or_else(|| PlsError::Data("AMOS matrix row missing".into()))?;
        let cells: Vec<&str> = line.split_whitespace().collect();
        if cells.len() < p + 1 {
            return Err(PlsError::Data("AMOS matrix row too short".into()));
        }
        for j in 0..p {
            matrix[i][j] = cells[j + 1]
                .parse::<f64>()
                .map_err(|_| PlsError::Data(format!("invalid AMOS value {:?}", cells[j + 1])))?;
        }
    }
    let diagonal_one = (0..p).all(|i| (matrix[i][i] - 1.0).abs() < 1e-6);
    let mut stddev = vec![1.0; p];
    let mut correlation = matrix.clone();
    if !diagonal_one {
        for i in 0..p {
            check_cancel(cancel)?;
            if matrix[i][i] <= 0.0 {
                return Err(PlsError::Data(
                    "AMOS covariance diagonal must be positive".into(),
                ));
            }
            stddev[i] = matrix[i][i].sqrt();
        }
        for i in 0..p {
            check_cancel(cancel)?;
            for j in 0..p {
                correlation[i][j] = matrix[i][j] / (stddev[i] * stddev[j]);
            }
        }
    }
    check_cancel(cancel)?;
    let cholesky =
        matrix_cholesky_with_cancel(&correlation, cancel, "AMOS matrix is not positive definite")?;
    check_cancel(cancel)?;
    if n <= p {
        return Err(PlsError::Data(format!(
            "AMOS matrix has {p} variables but only {n} cases; cases must exceed variables"
        )));
    }
    let mut basis = vec![vec![0.0; p]; n];
    for column in 0..p {
        check_cancel(cancel)?;
        let index = column + 1;
        let norm = ((index * (index + 1)) as f64).sqrt();
        for row in 0..=index {
            let raw = if row < index { 1.0 } else { -(index as f64) };
            basis[row][column] = raw / norm * (n as f64 - 1.0).sqrt();
        }
    }
    let mut rows = vec![vec![0.0; p]; n];
    for row in 0..n {
        if row % 1024 == 0 {
            check_cancel(cancel)?;
        }
        for column in 0..p {
            let z: f64 = (0..=column)
                .map(|k| basis[row][k] * cholesky[column][k])
                .sum();
            rows[row][column] = stddev[column] * z;
        }
    }
    check_cancel(cancel)?;
    Dataset::new(names, rows)
}

/// Returns the delimiter that auto-detection would choose for a text file.
pub fn detect_delimiter(path: &Path) -> pls_core::Result<u8> {
    detect_delimiter_with_cancel(path, None)
}

/// Cooperative-cancellable variant of [`detect_delimiter`]: scans the first
/// line in bounded byte chunks and checks cancellation per chunk. I/O failures
/// preserve the legacy path-bearing `PlsError::Data` message.
pub fn detect_delimiter_with_cancel(
    path: &Path,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<u8> {
    check_cancel(cancel)?;
    let mut file = std::fs::File::open(path)
        .map_err(|error| PlsError::Data(format!("{}: {error}", path.display())))?;
    let mut semicolons = 0usize;
    let mut commas = 0usize;
    let mut tabs = 0usize;
    let mut chunk = [0_u8; CANCEL_TEXT_CHUNK];
    'lines: loop {
        check_cancel(cancel)?;
        let read = file
            .read(&mut chunk)
            .map_err(|error| PlsError::Data(format!("{}: {error}", path.display())))?;
        if read == 0 {
            break;
        }
        check_cancel(cancel)?;
        for &byte in &chunk[..read] {
            match byte {
                b';' => semicolons += 1,
                b',' => commas += 1,
                b'\t' => tabs += 1,
                b'\n' => break 'lines,
                _ => {}
            }
        }
    }
    check_cancel(cancel)?;
    Ok(
        if (semicolons == 0 && commas == 0 && tabs == 0)
            || (semicolons >= commas && semicolons >= tabs)
        {
            b';'
        } else if commas >= tabs {
            b','
        } else {
            b'\t'
        },
    )
}

/// Detects the delimiter from the first line of `path`, then reads the file
/// with [`read_csv_with`]. Defaults to `;` when the first line contains none
/// of `;`, `,` or a tab.
pub fn read_csv_auto(path: &Path, strategy: MissingStrategy) -> pls_core::Result<Dataset> {
    let delimiter = detect_delimiter(path)?;
    read_csv_with(path, delimiter, strategy)
}

fn excel_cell_is_empty(cell: &calamine::Data) -> bool {
    match cell {
        calamine::Data::Empty => true,
        calamine::Data::String(text) => text.trim().is_empty(),
        _ => cell.to_string().trim().is_empty(),
    }
}

fn string_cell_value_with(
    text: &str,
    header: &str,
    marker: Option<&str>,
) -> pls_core::Result<Option<f64>> {
    if is_missing_with(text, marker) {
        return Ok(None);
    }
    if let Some(value) = parse_cell_with(text, marker, None) {
        return Ok(Some(value));
    }
    Err(PlsError::Data(format!(
        "column {header}: non-numeric value {text:?}"
    )))
}

fn excel_cell_value_with(
    cell: &calamine::Data,
    header: &str,
    marker: Option<&str>,
) -> pls_core::Result<Option<f64>> {
    match cell {
        calamine::Data::Float(value) => Ok(value.is_finite().then_some(*value)),
        calamine::Data::Int(value) => Ok(Some(*value as f64)),
        calamine::Data::Bool(value) => Ok(Some(if *value { 1.0 } else { 0.0 })),
        calamine::Data::Empty => Ok(None),
        calamine::Data::String(text) => string_cell_value_with(text, header, marker),
        calamine::Data::DateTime(_) => Err(PlsError::Data(format!(
            "column {header}: unsupported non-numeric value {cell}"
        ))),
        calamine::Data::DateTimeIso(_)
        | calamine::Data::DurationIso(_)
        | calamine::Data::Error(_) => string_cell_value_with(&cell.to_string(), header, marker),
    }
}

/// Reads an Excel/ODS workbook with calamine. The first non-empty row is the
/// header row; unnamed header cells are called `column_<n>`.
pub fn read_excel_with(
    path: &Path,
    sheet: Option<&str>,
    strategy: MissingStrategy,
) -> pls_core::Result<Dataset> {
    read_excel_with_options(path, sheet, strategy, None)
}

/// Reads an Excel/ODS workbook with an optional custom missing marker.
pub fn read_excel_with_options(
    path: &Path,
    sheet: Option<&str>,
    strategy: MissingStrategy,
    missing_marker: Option<&str>,
) -> pls_core::Result<Dataset> {
    read_excel_with_options_with_cancel(path, sheet, strategy, missing_marker, None)
}

pub fn read_excel_with_options_with_cancel(
    path: &Path,
    sheet: Option<&str>,
    strategy: MissingStrategy,
    missing_marker: Option<&str>,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Dataset> {
    use calamine::Reader as _;
    check_cancel(cancel)?;

    let mut workbook = calamine::open_workbook_auto(path)
        .map_err(|error| PlsError::Data(format!("{}: {error}", path.display())))?;
    check_cancel(cancel)?;
    let sheet_name = match sheet {
        Some(name) => {
            if workbook
                .sheet_names()
                .iter()
                .any(|sheet| sheet.as_str() == name)
            {
                name.to_string()
            } else {
                return Err(PlsError::Data(format!(
                    "{}: sheet {name:?} not found",
                    path.display()
                )));
            }
        }
        None => workbook
            .sheet_names()
            .into_iter()
            .next()
            .ok_or(PlsError::EmptyDataset)?,
    };
    let range = workbook
        .worksheet_range(&sheet_name)
        .map_err(|error| PlsError::Data(format!("{}: {error}", path.display())))?;
    check_cancel(cancel)?;
    let sheet_rows: Vec<&[calamine::Data]> = range.rows().collect();

    let Some(header_index) = sheet_rows
        .iter()
        .position(|row| !row.iter().all(excel_cell_is_empty))
    else {
        return Err(PlsError::EmptyDataset);
    };
    let header_row = sheet_rows[header_index];
    let mut headers: Vec<String> = header_row
        .iter()
        .enumerate()
        .map(|(index, cell)| {
            let text = cell.to_string().trim().to_string();
            if text.is_empty() {
                format!("column_{}", index + 1)
            } else {
                text
            }
        })
        .collect();
    // Drop trailing header cells that are entirely empty; the generated
    // names above only fill gaps between named columns.
    let last_named = header_row
        .iter()
        .rposition(|cell| !excel_cell_is_empty(cell))
        .unwrap_or(0);
    headers.truncate(last_named + 1);

    let mut rows: Vec<Vec<Option<f64>>> = Vec::new();
    for (row_index, row) in sheet_rows[header_index + 1..].iter().enumerate() {
        if row_index % 512 == 0 {
            check_cancel(cancel)?;
        }
        if row.iter().all(excel_cell_is_empty) {
            continue;
        }
        if row.len() != headers.len() {
            let trailing_empty =
                row.len() > headers.len() && row[headers.len()..].iter().all(excel_cell_is_empty);
            if !trailing_empty {
                return Err(PlsError::Data(format!(
                    "row has {} values, expected {}",
                    row.len(),
                    headers.len()
                )));
            }
        }
        let mut values = Vec::with_capacity(headers.len());
        for (index, header) in headers.iter().enumerate() {
            if index % 4096 == 0 {
                check_cancel(cancel)?;
            }
            values.push(excel_cell_value_with(&row[index], header, missing_marker)?);
        }
        rows.push(values);
    }

    finalize_dataset_with_cancel(headers, rows, strategy, cancel)
}

macro_rules! primitive_values {
    ($array:expr) => {
        $array
            .iter()
            .map(|value| value.map(|v| v as f64))
            .collect::<Vec<Option<f64>>>()
    };
}

fn spss_column(column: &ArrayRef, name: &str) -> pls_core::Result<Vec<Option<f64>>> {
    let any = column.as_any();
    if let Some(array) = any.downcast_ref::<Float64Array>() {
        Ok(primitive_values!(array))
    } else if let Some(array) = any.downcast_ref::<Float32Array>() {
        Ok(primitive_values!(array))
    } else if let Some(array) = any.downcast_ref::<Int8Array>() {
        Ok(primitive_values!(array))
    } else if let Some(array) = any.downcast_ref::<Int16Array>() {
        Ok(primitive_values!(array))
    } else if let Some(array) = any.downcast_ref::<Int32Array>() {
        Ok(primitive_values!(array))
    } else if let Some(array) = any.downcast_ref::<Int64Array>() {
        Ok(primitive_values!(array))
    } else if let Some(array) = any.downcast_ref::<UInt8Array>() {
        Ok(primitive_values!(array))
    } else if let Some(array) = any.downcast_ref::<UInt16Array>() {
        Ok(primitive_values!(array))
    } else if let Some(array) = any.downcast_ref::<UInt32Array>() {
        Ok(primitive_values!(array))
    } else if let Some(array) = any.downcast_ref::<UInt64Array>() {
        Ok(primitive_values!(array))
    } else if let Some(array) = any.downcast_ref::<BooleanArray>() {
        Ok((0..array.len())
            .map(|index| {
                if array.is_null(index) {
                    None
                } else if array.value(index) {
                    Some(1.0)
                } else {
                    Some(0.0)
                }
            })
            .collect())
    } else if let Some(array) = any.downcast_ref::<StringArray>() {
        Ok((0..array.len())
            .map(|index| {
                if array.is_null(index) {
                    None
                } else {
                    parse_cell(array.value(index))
                }
            })
            .collect())
    } else if let Some(array) = any.downcast_ref::<LargeStringArray>() {
        Ok((0..array.len())
            .map(|index| {
                if array.is_null(index) {
                    None
                } else {
                    parse_cell(array.value(index))
                }
            })
            .collect())
    } else {
        Err(PlsError::Data(format!(
            "unsupported SPSS column type for {name}"
        )))
    }
}

/// Reads an SPSS `.sav`/`.zsav` file with ambers.
pub fn read_spss_with(path: &Path, strategy: MissingStrategy) -> pls_core::Result<Dataset> {
    read_spss_with_cancel(path, strategy, None)
}

pub fn read_spss_with_cancel(
    path: &Path,
    strategy: MissingStrategy,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Dataset> {
    check_cancel(cancel)?;
    let (batch, meta) = ambers::read_sav(path)
        .map_err(|error| PlsError::Data(format!("{}: {error}", path.display())))?;
    check_cancel(cancel)?;
    let headers = if meta.variable_names.len() == batch.num_columns() {
        meta.variable_names
    } else {
        batch
            .schema()
            .fields()
            .iter()
            .map(|field| field.name().clone())
            .collect()
    };
    if headers.is_empty() {
        return Err(PlsError::EmptyDataset);
    }

    let mut columns: Vec<Vec<Option<f64>>> = Vec::with_capacity(headers.len());
    for (index, name) in headers.iter().enumerate() {
        check_cancel(cancel)?;
        columns.push(spss_column(batch.column(index), name)?);
    }

    let mut rows = Vec::with_capacity(batch.num_rows());
    for row_index in 0..batch.num_rows() {
        if row_index % 4096 == 0 {
            check_cancel(cancel)?;
        }
        rows.push(columns.iter().map(|column| column[row_index]).collect());
    }
    finalize_dataset_with_cancel(headers, rows, strategy, cancel)
}

/// Reads a data file, dispatching on its (lowercased) extension.
pub fn read_data(
    path: &Path,
    delimiter: Option<u8>,
    strategy: MissingStrategy,
) -> pls_core::Result<Dataset> {
    read_data_with_options(
        path,
        &ImportOptions {
            delimiter,
            missing_strategy: strategy,
            ..Default::default()
        },
    )
}

/// Reads a data file with full import options (delimiter, missing marker,
/// missing strategy and decimal separator).
pub fn read_data_with_options(path: &Path, options: &ImportOptions) -> pls_core::Result<Dataset> {
    read_data_with_options_with_cancel(path, options, None)
}

/// Cancellable data reader used by `Project::load_with_cancel` and the CLI.
/// CSV/TXT file reads, text-encoding decode, delimiter detection and
/// matrix/AMOS probing (UTF-8 validation/copy, line split and Cholesky) are
/// chunked and cancel between checks; record parsing and finalization check
/// cancellation per record/row/chunk, while third-party Excel/SPSS workbook
/// parsers remain one-shot between cancellation checks.
pub fn read_data_with_options_with_cancel(
    path: &Path,
    options: &ImportOptions,
    cancel: Option<&AtomicBool>,
) -> pls_core::Result<Dataset> {
    check_cancel(cancel)?;
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(extension.as_str(), "csv" | "txt" | "tsv" | "") {
        if let Some(dataset) = try_read_matrix_file_with_cancel(path, cancel)? {
            return Ok(dataset);
        }
    }
    check_cancel(cancel)?;
    let marker = options.missing_marker.as_deref();
    let decimal = options.decimal_separator;
    match extension.as_str() {
        "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" => read_excel_with_options_with_cancel(
            path,
            None,
            options.missing_strategy,
            marker,
            cancel,
        ),
        "sav" | "zsav" => read_spss_with_cancel(path, options.missing_strategy, cancel),
        "tsv" => read_csv_with_full_options_with_cancel(
            path,
            options.delimiter.unwrap_or(b'\t'),
            options.missing_strategy,
            marker,
            decimal,
            options.escape,
            options.encoding,
            cancel,
        ),
        _ => {
            let delimiter = match options.delimiter {
                Some(delimiter) => delimiter,
                None => {
                    check_cancel(cancel)?;
                    let delimiter = detect_delimiter_with_cancel(path, cancel)?;
                    check_cancel(cancel)?;
                    delimiter
                }
            };
            read_csv_with_full_options_with_cancel(
                path,
                delimiter,
                options.missing_strategy,
                marker,
                decimal,
                options.escape,
                options.encoding,
                cancel,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn write_temp_file(extension: &str, content: &str) -> PathBuf {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "pls_io_formats_test_{}_{}.{}",
            std::process::id(),
            unique,
            extension
        ));
        std::fs::write(&path, content).expect("write temp data file");
        path
    }

    fn remove(path: &Path) {
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn cancellable_read_data_with_options_matches_legacy_and_propagates_cancel() {
        let path = write_temp_file("csv", "a;b\n1;10\n;20\n3;30\n");
        let options = ImportOptions {
            delimiter: None,
            missing_strategy: MissingStrategy::MeanReplacement,
            ..Default::default()
        };
        let legacy = read_data_with_options(&path, &options).unwrap();
        let cancel = AtomicBool::new(true);
        assert!(matches!(
            read_data_with_options_with_cancel(&path, &options, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        let active = AtomicBool::new(false);
        let cancellable =
            read_data_with_options_with_cancel(&path, &options, Some(&active)).unwrap();
        remove(&path);
        assert_eq!(cancellable.columns, legacy.columns);
        assert_eq!(cancellable.rows, legacy.rows);
    }

    #[test]
    fn mean_replacement_fills_missing_with_column_mean() {
        let path = write_temp_file("csv", "a;b\n1;10\n;20\n3;30\n");
        let dataset = read_csv_with(&path, b';', MissingStrategy::MeanReplacement).unwrap();
        remove(&path);
        assert_eq!(dataset.columns, ["a", "b"]);
        assert_eq!(dataset.n_obs(), 3);
        assert_eq!(dataset.rows[1], [2.0, 20.0]);
    }

    #[test]
    fn casewise_deletion_drops_rows_with_missing_cells() {
        let path = write_temp_file("csv", "a;b\n1;10\n;20\n3;30\n");
        let dataset = read_csv_with(&path, b';', MissingStrategy::CasewiseDeletion).unwrap();
        remove(&path);
        assert_eq!(dataset.n_obs(), 2);
        assert_eq!(dataset.rows, [[1.0, 10.0], [3.0, 30.0]]);
    }

    #[test]
    fn auto_detects_comma_and_semicolon() {
        let comma_path = write_temp_file("csv", "a,b\n1,2\n3,4\n");
        let comma = read_csv_auto(&comma_path, MissingStrategy::MeanReplacement).unwrap();
        remove(&comma_path);
        assert_eq!(comma.columns, ["a", "b"]);
        assert_eq!(comma.rows, [[1.0, 2.0], [3.0, 4.0]]);

        let semicolon_path = write_temp_file("csv", "a;b\n1;2\n3;4\n");
        let semicolon = read_csv_auto(&semicolon_path, MissingStrategy::MeanReplacement).unwrap();
        remove(&semicolon_path);
        assert_eq!(semicolon.columns, ["a", "b"]);
        assert_eq!(semicolon.rows, [[1.0, 2.0], [3.0, 4.0]]);
    }

    #[test]
    fn read_data_dispatches_csv_and_txt() {
        let csv_path = write_temp_file("csv", "a;b\n1;2\n3;4\n");
        let csv_dataset = read_data(&csv_path, None, MissingStrategy::MeanReplacement).unwrap();
        remove(&csv_path);
        assert_eq!(csv_dataset.columns, ["a", "b"]);
        assert_eq!(csv_dataset.rows, [[1.0, 2.0], [3.0, 4.0]]);

        let txt_path = write_temp_file("txt", "a,b\n1,2\n3,4\n");
        let txt_dataset = read_data(&txt_path, None, MissingStrategy::MeanReplacement).unwrap();
        remove(&txt_path);
        assert_eq!(txt_dataset.columns, ["a", "b"]);
        assert_eq!(txt_dataset.rows, [[1.0, 2.0], [3.0, 4.0]]);
    }

    #[test]
    fn casewise_deletion_errors_when_no_complete_rows_remain() {
        let path = write_temp_file("csv", "a;b\n1;\n;2\n");
        let error = read_csv_with(&path, b';', MissingStrategy::CasewiseDeletion).unwrap_err();
        remove(&path);
        assert!(matches!(
            error,
            PlsError::Data(ref message) if message == "casewise deletion removed every observation"
        ));
    }

    #[test]
    fn mean_replacement_errors_when_a_column_has_no_values() {
        let path = write_temp_file("csv", "a;b\n;1\n;2\n");
        let error = read_csv_with(&path, b';', MissingStrategy::MeanReplacement).unwrap_err();
        remove(&path);
        assert!(matches!(
            error,
            PlsError::Data(ref message) if message == "column a has no numeric values"
        ));
    }

    #[test]
    fn import_options_support_marker_decimal_and_missing_strategies() {
        let path = write_temp_file("csv", "a;b\n1,5;-99\n;-99\n3,5;20\n");
        let dataset = read_csv_with_options(
            &path,
            b';',
            MissingStrategy::MeanReplacement,
            Some("-99"),
            Some(','),
        )
        .unwrap();
        assert_eq!(dataset.columns, ["a", "b"]);
        assert!((dataset.rows[0][0] - 1.5).abs() < 1e-9);
        assert!((dataset.rows[1][0] - 2.5).abs() < 1e-9);
        assert_eq!(dataset.rows[0][1], 20.0);
        assert_eq!(dataset.rows[1][1], 20.0);

        let pairwise = read_csv_with_options(
            &path,
            b';',
            MissingStrategy::PairwiseDeletion,
            Some("-99"),
            Some(','),
        )
        .unwrap();
        assert_eq!(pairwise.n_obs(), 3);
        assert!(pairwise.rows[1][0].is_nan());
        let raw = read_csv_with_options(&path, b';', MissingStrategy::None, Some("-99"), Some(','))
            .unwrap();
        assert!(raw.rows[0][1].is_nan());
        assert!(raw.rows[1][0].is_nan());
        remove(&path);
    }

    #[test]
    fn reads_pasted_delimited_text() {
        let tsv = "a\tb\n1\t2\n3\t4\n";
        let dataset = read_delimited_text(tsv, None, MissingStrategy::MeanReplacement).unwrap();
        assert_eq!(dataset.columns, ["a", "b"]);
        assert_eq!(dataset.rows, [[1.0, 2.0], [3.0, 4.0]]);
        let csv_text = "a,b\n1,2\n3,4\n";
        let dataset =
            read_delimited_text(csv_text, None, MissingStrategy::MeanReplacement).unwrap();
        assert_eq!(dataset.rows, [[1.0, 2.0], [3.0, 4.0]]);
        let spaced = "a b\n1 2\n3 4\n";
        let dataset = read_delimited_text(spaced, None, MissingStrategy::MeanReplacement).unwrap();
        assert_eq!(dataset.columns, ["a", "b"]);
        assert_eq!(dataset.rows, [[1.0, 2.0], [3.0, 4.0]]);
        let empty = read_delimited_text("   \n", None, MissingStrategy::MeanReplacement);
        assert!(empty.is_err());
    }

    #[test]
    fn cancellable_csv_record_parsing_and_delimited_text_match_legacy_and_propagate_cancel() {
        let mut content = String::from("a;b\n");
        for index in 0..2500 {
            content.push_str(&format!("{};{}\n", index as f64 * 0.5, index as f64 + 1.0));
        }
        let path = write_temp_file("csv", &content);
        let options = ImportOptions {
            delimiter: None,
            missing_strategy: MissingStrategy::MeanReplacement,
            ..Default::default()
        };
        let legacy = read_data_with_options(&path, &options).unwrap();
        let active = AtomicBool::new(false);
        let cancellable =
            read_data_with_options_with_cancel(&path, &options, Some(&active)).unwrap();
        assert_eq!(cancellable.columns, legacy.columns);
        assert_eq!(cancellable.rows, legacy.rows);
        assert_eq!(cancellable.n_obs(), 2500);
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            read_data_with_options_with_cancel(&path, &options, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        remove(&path);

        for text in [
            "a\tb\n1\t2\n3\t4\n",
            "a,b\n1,2\n3,4\n",
            "a b\n1 2\n3 4\n",
            "a;b\n1;2\n3;4\n",
        ] {
            let legacy = read_delimited_text(text, None, MissingStrategy::MeanReplacement).unwrap();
            let cancellable = read_delimited_text_with_cancel(
                text,
                None,
                MissingStrategy::MeanReplacement,
                Some(&active),
            )
            .unwrap();
            assert_eq!(cancellable.columns, legacy.columns);
            assert_eq!(cancellable.rows, legacy.rows);
            assert!(matches!(
                read_delimited_text_with_cancel(
                    text,
                    None,
                    MissingStrategy::MeanReplacement,
                    Some(&cancelled)
                ),
                Err(PlsError::Cancelled)
            ));
        }
    }

    #[test]
    fn reads_smartpls_correlation_and_covariance_matrix_files() {
        let corr_path = write_temp_file(
            "csv",
            "cor;x;y;z;#mean;#stddev;#cases\nx;1;0.5;0.2;10;2;100\ny;0.5;1;0.3;20;3;100\nz;0.2;0.3;1;30;4;100\n",
        );
        let dataset = read_data(&corr_path, None, MissingStrategy::MeanReplacement).unwrap();
        assert_eq!(dataset.columns, vec!["x", "y", "z"]);
        assert_eq!(dataset.n_obs(), 100);
        let corr = dataset.correlation_matrix();
        assert!((corr[0][1] - 0.5).abs() < 1e-9, "corr xy = {}", corr[0][1]);
        assert!((corr[0][2] - 0.2).abs() < 1e-9, "corr xz = {}", corr[0][2]);
        assert!((corr[1][2] - 0.3).abs() < 1e-9, "corr yz = {}", corr[1][2]);
        let means = dataset.means();
        let sds = dataset.standard_deviations();
        assert!((means[0] - 10.0).abs() < 1e-9);
        assert!((sd_val(&sds, 1) - 3.0).abs() < 1e-9);
        remove(&corr_path);

        let cov_path = write_temp_file("csv", "cov;x;y;#mean;#cases\nx;4;1;10;100\ny;1;9;20;100\n");
        let dataset = read_data(&cov_path, None, MissingStrategy::MeanReplacement).unwrap();
        assert_eq!(dataset.columns, vec!["x", "y"]);
        let corr = dataset.correlation_matrix();
        assert!(
            (corr[0][1] - (1.0 / 6.0)).abs() < 1e-9,
            "cov->corr = {}",
            corr[0][1]
        );
        let sds = dataset.standard_deviations();
        assert!((sds[0] - 2.0).abs() < 1e-9);
        assert!((sds[1] - 3.0).abs() < 1e-9);
        remove(&cov_path);
    }

    fn sd_val(values: &[f64], index: usize) -> f64 {
        values[index]
    }

    #[test]
    fn reads_numeric_excel_workbook_with_missing_cells() {
        let path =
            std::env::temp_dir().join(format!("sembery_excel_test_{}.xlsx", std::process::id()));
        let mut workbook = rust_xlsxwriter::Workbook::new();
        let sheet = workbook.add_worksheet();
        sheet.write_string(0, 0, "a").unwrap();
        sheet.write_string(0, 1, "b").unwrap();
        sheet.write_number(1, 0, 1.5).unwrap();
        sheet.write_number(1, 1, 2.0).unwrap();
        sheet.write_number(2, 0, 3.5).unwrap();
        sheet.write_number(3, 0, 5.0).unwrap();
        sheet.write_number(3, 1, 6.0).unwrap();
        workbook.save(&path).unwrap();

        let mean = read_excel_with(&path, None, MissingStrategy::MeanReplacement).unwrap();
        assert_eq!(mean.columns, ["a", "b"]);
        assert_eq!(mean.n_obs(), 3);
        assert!((mean.rows[1][1] - 4.0).abs() < 1e-9);
        let casewise = read_excel_with(&path, None, MissingStrategy::CasewiseDeletion).unwrap();
        assert_eq!(casewise.n_obs(), 2);
        assert_eq!(casewise.rows[1], vec![5.0, 6.0]);
        remove(&path);
    }

    #[test]
    fn reads_generated_spss_sav_fixture_with_missing_values() {
        use std::sync::Arc;

        use arrow::array::{Float64Array, Int32Array};
        use arrow::datatypes::{DataType, Field, Schema};
        use arrow::record_batch::RecordBatch;

        let schema = Arc::new(Schema::new(vec![
            Field::new("a", DataType::Float64, true),
            Field::new("b", DataType::Int32, true),
        ]));
        let a = Float64Array::from(vec![Some(1.5), None, Some(3.5), Some(5.0)]);
        let b = Int32Array::from(vec![Some(2), Some(4), None, Some(6)]);
        let batch = RecordBatch::try_new(schema.clone(), vec![Arc::new(a), Arc::new(b)]).unwrap();
        let metadata = ambers::SpssMetadata::from_arrow_schema(schema.as_ref());
        let path =
            std::env::temp_dir().join(format!("sembery_spss_fixture_{}.sav", std::process::id()));
        ambers::write_sav(&path, &batch, &metadata, ambers::Compression::None, None).unwrap();

        let replaced = read_data(&path, None, MissingStrategy::MeanReplacement).unwrap();
        assert_eq!(replaced.columns, ["a", "b"]);
        assert_eq!(replaced.n_obs(), 4);
        assert!((replaced.rows[1][0] - 10.0 / 3.0).abs() < 1e-9);
        assert_eq!(replaced.rows[2][1], 4.0);
        assert_eq!(replaced.rows[0], vec![1.5, 2.0]);

        let casewise = read_spss_with(&path, MissingStrategy::CasewiseDeletion).unwrap();
        assert_eq!(casewise.n_obs(), 2);
        assert_eq!(casewise.rows[0], vec![1.5, 2.0]);
        assert_eq!(casewise.rows[1], vec![5.0, 6.0]);
        remove(&path);
    }

    #[test]
    fn csv_fixtures_comma_semicolon_tab_and_decimal_comma_locale() {
        for (name, content, delimiter) in [
            ("comma.csv", "a,b\n1,2\n3,4\n", None),
            ("semi.csv", "a;b\n1;2\n3;4\n", None),
            ("tab.tsv", "a\tb\n1\t2\n3\t4\n", None),
        ] {
            let path = write_temp_file(name.rsplit('.').next().unwrap(), content);
            let dataset = read_data(&path, delimiter, MissingStrategy::MeanReplacement).unwrap();
            assert_eq!(dataset.columns, ["a", "b"], "{name}");
            assert_eq!(dataset.rows, [[1.0, 2.0], [3.0, 4.0]], "{name}");
            remove(&path);
        }
        // Explicit sources for each extension.
        let tsv = write_temp_file("tsv", "a\tb\n1\t2\n3\t4\n");
        let dataset = read_data(&tsv, None, MissingStrategy::MeanReplacement).unwrap();
        assert_eq!(dataset.rows, [[1.0, 2.0], [3.0, 4.0]]);
        remove(&tsv);
        let explicit_tab = write_temp_file("txt", "a\tb\n1\t2\n3\t4\n");
        let dataset =
            read_data(&explicit_tab, Some(b'\t'), MissingStrategy::MeanReplacement).unwrap();
        assert_eq!(dataset.rows, [[1.0, 2.0], [3.0, 4.0]]);
        remove(&explicit_tab);

        // Indonesia/EU locale: decimal comma and dot thousands separator.
        let locale = write_temp_file("csv", "a;b\n1,5;1.234,25\n3,5;4,75\n");
        let dataset = read_data_with_options(
            &locale,
            &ImportOptions {
                delimiter: Some(b';'),
                missing_strategy: MissingStrategy::MeanReplacement,
                missing_marker: None,
                decimal_separator: Some(','),
                ..Default::default()
            },
        )
        .unwrap();
        assert!((dataset.rows[0][0] - 1.5).abs() < 1e-9);
        assert!((dataset.rows[0][1] - 1234.25).abs() < 1e-9);
        assert!((dataset.rows[1][1] - 4.75).abs() < 1e-9);
        remove(&locale);

        // US locale: decimal dot and comma thousands separator.
        let us = write_temp_file("csv", "a,b\n1.5,\"1,234.25\"\n3.5,4.75\n");
        let dataset = read_data_with_options(
            &us,
            &ImportOptions {
                delimiter: Some(b','),
                missing_strategy: MissingStrategy::MeanReplacement,
                missing_marker: None,
                decimal_separator: Some('.'),
                ..Default::default()
            },
        )
        .unwrap();
        assert!((dataset.rows[0][0] - 1.5).abs() < 1e-9);
        assert!((dataset.rows[0][1] - 1234.25).abs() < 1e-9);
        remove(&us);
    }

    #[test]
    fn custom_marker_minus_99_blank_cells_and_each_missing_strategy() {
        let path = write_temp_file("csv", "a;b\n1;10\n-99;20\n3;-99\n;30\n5;40\n");
        let options = |strategy| ImportOptions {
            delimiter: Some(b';'),
            missing_strategy: strategy,
            missing_marker: Some("-99".into()),
            decimal_separator: Some('.'),
            ..Default::default()
        };
        let mean =
            read_data_with_options(&path, &options(MissingStrategy::MeanReplacement)).unwrap();
        assert_eq!(mean.n_obs(), 5);
        assert!((mean.means()[0] - 3.0).abs() < 1e-9);
        assert!((mean.means()[1] - 25.0).abs() < 1e-9);
        assert!((mean.rows[1][0] - 3.0).abs() < 1e-9);
        assert!((mean.rows[2][1] - 25.0).abs() < 1e-9);

        let casewise =
            read_data_with_options(&path, &options(MissingStrategy::CasewiseDeletion)).unwrap();
        assert_eq!(casewise.n_obs(), 2);
        assert_eq!(casewise.rows, [[1.0, 10.0], [5.0, 40.0]]);
        assert!((casewise.means()[0] - 3.0).abs() < 1e-9);
        assert!((casewise.means()[1] - 25.0).abs() < 1e-9);

        let none = read_data_with_options(&path, &options(MissingStrategy::None)).unwrap();
        assert_eq!(none.n_obs(), 5);
        let mean_missing = none.rows.iter().filter(|row| row[0].is_nan()).count();
        let b_missing = none.rows.iter().filter(|row| row[1].is_nan()).count();
        assert_eq!(mean_missing, 2);
        assert_eq!(b_missing, 1);
        assert!((none.means()[0] - 3.0).abs() < 1e-9);
        assert!((none.means()[1] - 25.0).abs() < 1e-9);

        let pairwise =
            read_data_with_options(&path, &options(MissingStrategy::PairwiseDeletion)).unwrap();
        assert_eq!(pairwise.n_obs(), 5);
        assert!(pairwise.rows[1][0].is_nan());
        assert!(pairwise.rows[2][1].is_nan());
        assert!((pairwise.means()[0] - 3.0).abs() < 1e-9);
        assert!((pairwise.means()[1] - 25.0).abs() < 1e-9);
        remove(&path);
    }

    #[test]
    fn text_column_rejection_message_names_column_and_value() {
        let path = write_temp_file("csv", "a;b\n1;2\nfoo;3\n");
        let error = read_data(&path, Some(b';'), MissingStrategy::MeanReplacement).unwrap_err();
        remove(&path);
        match error {
            PlsError::Data(message) => {
                assert!(message.contains("column a"), "{message}");
                assert!(message.contains("non-numeric"), "{message}");
                assert!(message.contains("foo"), "{message}");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn preview_reports_cases_missing_and_observed_bounds() {
        let path = write_temp_file("csv", "a;b\n1;10\n-99;20\n3;-99\n;30\n5;40\n");
        let preview = preview_data_with_options(
            &path,
            &ImportOptions {
                delimiter: Some(b';'),
                missing_strategy: MissingStrategy::CasewiseDeletion,
                missing_marker: Some("-99".into()),
                ..Default::default()
            },
        )
        .unwrap();
        // Preview reports raw cases before casewise deletion and raw missing.
        assert_eq!(preview.cases, 5);
        assert_eq!(preview.missing_total(), 3);
        let a = preview.column("a").unwrap();
        assert_eq!(a.missing, 2);
        assert_eq!(a.observed_min, Some(1.0));
        assert_eq!(a.observed_max, Some(5.0));
        let b = preview.column("b").unwrap();
        assert_eq!(b.missing, 1);
        assert_eq!(b.observed_min, Some(10.0));
        assert_eq!(b.observed_max, Some(40.0));
        assert_eq!(preview.names(), vec!["a", "b"]);
        remove(&path);
    }

    #[test]
    fn escape_character_and_text_encoding_are_applied() {
        // Windows-1252 header (café) decodes correctly; UTF-8 rejects it clearly.
        let encoded = write_temp_file("csv", "caf\u{e9};a\n1;2\n");
        let _ = std::fs::remove_file(&encoded);
        let bytes: &[u8] = b"caf\xe9;a\n1;2\n";
        let path = std::env::temp_dir().join(format!(
            "pls_io_formats_encoding_{}.csv",
            std::process::id()
        ));
        std::fs::write(&path, bytes).unwrap();
        let dataset = read_data_with_options(
            &path,
            &ImportOptions {
                delimiter: Some(b';'),
                encoding: TextEncoding::Windows1252,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(dataset.columns, ["café", "a"]);
        let error = read_data_with_options(
            &path,
            &ImportOptions {
                delimiter: Some(b';'),
                encoding: TextEncoding::Utf8,
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(error.to_string().contains("not valid UTF-8"), "{error}");
        let latin = read_data_with_options(
            &path,
            &ImportOptions {
                delimiter: Some(b';'),
                encoding: TextEncoding::Latin1,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(latin.columns, ["café", "a"]);
        remove(&path);

        // Backslash escape character allows an escaped quote in a quoted header.
        let escaped = b"\"col\\\"x\";b\n1;2\n";
        let path =
            std::env::temp_dir().join(format!("pls_io_formats_escape_{}.csv", std::process::id()));
        std::fs::write(&path, escaped).unwrap();
        let dataset = read_data_with_options(
            &path,
            &ImportOptions {
                delimiter: Some(b';'),
                escape: Some(b'\\'),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(dataset.columns, ["col\"x", "b"]);
        remove(&path);
    }

    #[test]
    fn cancellable_text_encoding_decode_matches_legacy_and_propagates_cancel() {
        // Multi-byte characters straddle the internal 4 KiB decode chunk.
        let mut text = String::from("a;b\n");
        for index in 0..3000 {
            if index % 3 == 0 {
                text.push('é');
            } else if index % 3 == 1 {
                text.push('漢');
            } else {
                text.push('x');
            }
        }
        let utf8 = text.as_bytes();
        let legacy_utf8 = TextEncoding::Utf8.decode(utf8).unwrap();
        assert_eq!(legacy_utf8, text);
        let active = AtomicBool::new(false);
        assert_eq!(
            TextEncoding::Utf8
                .decode_with_cancel(utf8, Some(&active))
                .unwrap(),
            legacy_utf8
        );
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            TextEncoding::Utf8.decode_with_cancel(utf8, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        // Invalid UTF-8 preserves the legacy error text.
        let invalid: &[u8] = b"caf\xe9;a\n";
        let legacy_error = TextEncoding::Utf8.decode(invalid).unwrap_err().to_string();
        assert!(legacy_error.contains("not valid UTF-8"));
        assert_eq!(
            TextEncoding::Utf8
                .decode_with_cancel(invalid, Some(&active))
                .unwrap_err()
                .to_string(),
            legacy_error
        );
        // Windows-1252 and Latin-1 across many decode chunks.
        let bytes: Vec<u8> = (0u8..=255).cycle().take(20000).collect();
        for encoding in [TextEncoding::Windows1252, TextEncoding::Latin1] {
            let legacy = encoding.decode(&bytes).unwrap();
            assert_eq!(
                encoding.decode_with_cancel(&bytes, Some(&active)).unwrap(),
                legacy
            );
            assert!(matches!(
                encoding.decode_with_cancel(&bytes, Some(&cancelled)),
                Err(PlsError::Cancelled)
            ));
        }
    }

    #[test]
    fn cancellable_detect_delimiter_matches_legacy_and_propagates_cancel() {
        let long_first_line = format!("a{};b\n", "x".repeat(9000));
        let cases: [(&str, &str); 5] = [
            ("semi", "a;b\n1,2\n"),
            ("comma", "a,b\tc\n"),
            ("tab", "a\tb,c;d\n"),
            ("long", &long_first_line),
            ("crlf", "a,b\r\n1,2\r\n"),
        ];
        for (_name, content) in cases {
            let path = write_temp_file("csv", content);
            let legacy = detect_delimiter(&path).unwrap();
            let active = AtomicBool::new(false);
            assert_eq!(
                detect_delimiter_with_cancel(&path, Some(&active)).unwrap(),
                legacy
            );
            let cancelled = AtomicBool::new(true);
            assert!(matches!(
                detect_delimiter_with_cancel(&path, Some(&cancelled)),
                Err(PlsError::Cancelled)
            ));
            remove(&path);
        }
        let no_delimiters = write_temp_file("csv", "single\n");
        assert_eq!(detect_delimiter(&no_delimiters).unwrap(), b';');
        let active = AtomicBool::new(false);
        assert_eq!(
            detect_delimiter_with_cancel(&no_delimiters, Some(&active)).unwrap(),
            b';'
        );
        remove(&no_delimiters);
        let missing = std::env::temp_dir().join(format!(
            "pls_io_missing_delimiter_{}.csv",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&missing);
        let legacy_error = detect_delimiter(&missing).unwrap_err().to_string();
        let error = detect_delimiter_with_cancel(&missing, Some(&active))
            .unwrap_err()
            .to_string();
        assert_eq!(error, legacy_error);
        assert!(error.contains(&missing.display().to_string()));
    }

    #[test]
    fn cancellable_matrix_and_amos_readers_match_legacy_and_propagate_cancel() {
        let matrix = "cor;x1;x2;x3;#mean;#stddev;#cases\nx1;1;0.5;0.3;1.0;1.0;30\nx2;0.5;1;0.4;2.0;1.5;30\nx3;0.3;0.4;1;3.0;2.0;30\n";
        let path = write_temp_file("csv", matrix);
        let legacy = try_read_matrix_file(&path).unwrap().unwrap();
        let active = AtomicBool::new(false);
        let cancellable = try_read_matrix_file_with_cancel(&path, Some(&active))
            .unwrap()
            .unwrap();
        assert_eq!(cancellable.columns, legacy.columns);
        assert_eq!(cancellable.rows.len(), legacy.rows.len());
        for (a, b) in cancellable.rows.iter().zip(&legacy.rows) {
            for (x, y) in a.iter().zip(b) {
                assert!((x - y).abs() < 1e-12);
            }
        }
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            try_read_matrix_file_with_cancel(&path, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        remove(&path);

        let amos =
            "Sample Size\n30\nCorrelations\nx1 x2 x3\nx1 1 0.5 0.3\nx2 0.5 1 0.4\nx3 0.3 0.4 1\n";
        let path = write_temp_file("txt", amos);
        let legacy = try_read_matrix_file(&path).unwrap().unwrap();
        let cancellable = try_read_matrix_file_with_cancel(&path, Some(&active))
            .unwrap()
            .unwrap();
        assert_eq!(cancellable.columns, legacy.columns);
        assert_eq!(cancellable.rows.len(), legacy.rows.len());
        for (a, b) in cancellable.rows.iter().zip(&legacy.rows) {
            for (x, y) in a.iter().zip(b) {
                assert!((x - y).abs() < 1e-12);
            }
        }
        assert!(matches!(
            try_read_matrix_file_with_cancel(&path, Some(&cancelled)),
            Err(PlsError::Cancelled)
        ));
        remove(&path);
    }
}
