//! Data import formats (CSV, Excel, SPSS) and missing-value strategies.

use std::io::BufRead;
use std::path::Path;

use arrow_array::array::{
    BooleanArray, Float32Array, Float64Array, Int8Array, Int16Array, Int32Array, Int64Array,
    LargeStringArray, StringArray, UInt8Array, UInt16Array, UInt32Array, UInt64Array,
};
use arrow_array::{Array as _, ArrayRef};
use pls_core::{Dataset, PlsError};

use crate::parse_cell;

/// How missing values in an imported dataset are handled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissingStrategy {
    /// Replace each missing value with its column mean.
    #[default]
    MeanReplacement,
    /// Drop every row that contains a missing value.
    CasewiseDeletion,
}

fn is_missing_marker(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed.is_empty()
        || trimmed == "."
        || trimmed.eq_ignore_ascii_case("na")
        || trimmed.eq_ignore_ascii_case("nan")
}

/// Applies a missing-value strategy to raw cells (`None` = missing) and
/// builds the final dataset.
fn finalize_dataset(
    headers: Vec<String>,
    rows: Vec<Vec<Option<f64>>>,
    strategy: MissingStrategy,
) -> pls_core::Result<Dataset> {
    if headers.is_empty() || rows.is_empty() {
        return Err(PlsError::EmptyDataset);
    }
    for (index, row) in rows.iter().enumerate() {
        if row.len() != headers.len() {
            return Err(PlsError::RaggedRow(index, row.len(), headers.len()));
        }
    }

    let mut means = Vec::with_capacity(headers.len());
    for (index, header) in headers.iter().enumerate() {
        let mut sum = 0.0;
        let mut count = 0_usize;
        for row in &rows {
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

    let rows = match strategy {
        MissingStrategy::MeanReplacement => rows
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .map(|(index, value)| value.unwrap_or(means[index]))
                    .collect()
            })
            .collect(),
        MissingStrategy::CasewiseDeletion => {
            let kept: Vec<Vec<f64>> = rows
                .iter()
                .filter(|row| row.iter().all(Option::is_some))
                .map(|row| row.iter().map(|value| value.unwrap()).collect())
                .collect();
            if kept.is_empty() {
                return Err(PlsError::Data(
                    "casewise deletion removed every observation".to_string(),
                ));
            }
            kept
        }
    };

    Dataset::new(headers, rows)
}

/// Reads a numeric delimited-text file, applying `strategy` to missing cells.
pub fn read_csv_with(
    path: &Path,
    delimiter: u8,
    strategy: MissingStrategy,
) -> pls_core::Result<Dataset> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .flexible(false)
        .from_path(path)
        .map_err(|error| PlsError::Data(format!("{}: {error}", path.display())))?;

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
        let record = record.map_err(|error| PlsError::Data(error.to_string()))?;
        if record.len() != headers.len() {
            return Err(PlsError::RaggedRow(rows.len(), record.len(), headers.len()));
        }
        rows.push(record.iter().map(parse_cell).collect());
    }

    finalize_dataset(headers, rows, strategy)
}

/// Detects the delimiter from the first line of `path`, then reads the file
/// with [`read_csv_with`]. Defaults to `;` when the first line contains none
/// of `;`, `,` or a tab.
pub fn read_csv_auto(path: &Path, strategy: MissingStrategy) -> pls_core::Result<Dataset> {
    let file = std::fs::File::open(path)
        .map_err(|error| PlsError::Data(format!("{}: {error}", path.display())))?;
    let mut first_line = Vec::new();
    std::io::BufReader::new(file)
        .read_until(b'\n', &mut first_line)
        .map_err(|error| PlsError::Data(format!("{}: {error}", path.display())))?;

    let semicolons = first_line.iter().filter(|&&byte| byte == b';').count();
    let commas = first_line.iter().filter(|&&byte| byte == b',').count();
    let tabs = first_line.iter().filter(|&&byte| byte == b'\t').count();
    let delimiter = if (semicolons == 0 && commas == 0 && tabs == 0)
        || (semicolons >= commas && semicolons >= tabs)
    {
        b';'
    } else if commas >= tabs {
        b','
    } else {
        b'\t'
    };
    read_csv_with(path, delimiter, strategy)
}

fn excel_cell_is_empty(cell: &calamine::Data) -> bool {
    match cell {
        calamine::Data::Empty => true,
        calamine::Data::String(text) => text.trim().is_empty(),
        _ => cell.to_string().trim().is_empty(),
    }
}

fn string_cell_value(text: &str, header: &str) -> pls_core::Result<Option<f64>> {
    if let Some(value) = parse_cell(text) {
        return Ok(Some(value));
    }
    if is_missing_marker(text) {
        return Ok(None);
    }
    Err(PlsError::Data(format!(
        "column {header}: non-numeric value {text:?}"
    )))
}

fn excel_cell_value(cell: &calamine::Data, header: &str) -> pls_core::Result<Option<f64>> {
    match cell {
        calamine::Data::Float(value) => Ok(value.is_finite().then_some(*value)),
        calamine::Data::Int(value) => Ok(Some(*value as f64)),
        calamine::Data::Bool(value) => Ok(Some(if *value { 1.0 } else { 0.0 })),
        calamine::Data::Empty => Ok(None),
        calamine::Data::String(text) => string_cell_value(text, header),
        calamine::Data::DateTime(_) => Err(PlsError::Data(format!(
            "column {header}: unsupported non-numeric value {cell}"
        ))),
        calamine::Data::DateTimeIso(_)
        | calamine::Data::DurationIso(_)
        | calamine::Data::Error(_) => string_cell_value(&cell.to_string(), header),
    }
}

/// Reads an Excel/ODS workbook with calamine. The first non-empty row is the
/// header row; unnamed header cells are called `column_<n>`.
pub fn read_excel_with(
    path: &Path,
    sheet: Option<&str>,
    strategy: MissingStrategy,
) -> pls_core::Result<Dataset> {
    use calamine::Reader as _;

    let mut workbook = calamine::open_workbook_auto(path)
        .map_err(|error| PlsError::Data(format!("{}: {error}", path.display())))?;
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
    for row in &sheet_rows[header_index + 1..] {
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
            values.push(excel_cell_value(&row[index], header)?);
        }
        rows.push(values);
    }

    finalize_dataset(headers, rows, strategy)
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
    let (batch, meta) = ambers::read_sav(path)
        .map_err(|error| PlsError::Data(format!("{}: {error}", path.display())))?;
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
        columns.push(spss_column(batch.column(index), name)?);
    }

    let mut rows = Vec::with_capacity(batch.num_rows());
    for row_index in 0..batch.num_rows() {
        rows.push(columns.iter().map(|column| column[row_index]).collect());
    }
    finalize_dataset(headers, rows, strategy)
}

/// Reads a data file, dispatching on its (lowercased) extension.
pub fn read_data(
    path: &Path,
    delimiter: Option<u8>,
    strategy: MissingStrategy,
) -> pls_core::Result<Dataset> {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match extension.as_str() {
        "xlsx" | "xls" | "xlsm" | "xlsb" | "ods" => read_excel_with(path, None, strategy),
        "sav" | "zsav" => read_spss_with(path, strategy),
        "tsv" => read_csv_with(path, delimiter.unwrap_or(b'\t'), strategy),
        _ => match delimiter {
            Some(delimiter) => read_csv_with(path, delimiter, strategy),
            None => read_csv_auto(path, strategy),
        },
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
}
