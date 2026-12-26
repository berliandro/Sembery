use std::sync::atomic::AtomicBool;

use serde::{Deserialize, Serialize};

use crate::error::{PlsError, Result, check_cancel};
use crate::linalg;

/// A numeric dataset with named columns.
///
/// Rows are stored as supplied so bootstrap resampling and row filters preserve
/// the original observation order. All algorithm code standardises columns on
/// demand.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Dataset {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<f64>>,
}

impl Dataset {
    /// Creates a dataset after checking every row has the expected width.
    pub fn new(columns: Vec<String>, rows: Vec<Vec<f64>>) -> Result<Self> {
        if columns.is_empty() {
            return Err(PlsError::EmptyDataset);
        }
        for (i, row) in rows.iter().enumerate() {
            if row.len() != columns.len() {
                return Err(PlsError::RaggedRow(i, row.len(), columns.len()));
            }
        }
        Ok(Self { columns, rows })
    }

    pub fn n_obs(&self) -> usize {
        self.rows.len()
    }

    pub fn n_vars(&self) -> usize {
        self.columns.len()
    }

    /// Returns one column as an owned vector.
    pub fn column(&self, index: usize) -> Vec<f64> {
        self.column_with_cancel(index, None).unwrap_or_default()
    }

    /// Cancellable column extraction (checks at start and every 4096 rows).
    /// Public additive variant; the legacy `column` wrapper calls it with no
    /// cancellation flag and keeps its original infallible signature.
    pub fn column_with_cancel(
        &self,
        index: usize,
        cancel: Option<&AtomicBool>,
    ) -> Result<Vec<f64>> {
        check_cancel(cancel)?;
        let mut values = Vec::with_capacity(self.rows.len());
        for (row_index, row) in self.rows.iter().enumerate() {
            if row_index % 4096 == 0 {
                check_cancel(cancel)?;
            }
            values.push(row[index]);
        }
        Ok(values)
    }

    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|column| column == name)
    }

    /// Returns a new dataset containing only the listed rows.
    pub fn subset_rows(&self, indices: &[usize]) -> Self {
        self.subset_rows_with_cancel(indices, None)
            .unwrap_or_else(|_| self.clone())
    }

    /// Cancellable row subsetting (checks every 4096 selected rows).
    pub(crate) fn subset_rows_with_cancel(
        &self,
        indices: &[usize],
        cancel: Option<&AtomicBool>,
    ) -> Result<Self> {
        check_cancel(cancel)?;
        let mut rows = Vec::with_capacity(indices.len());
        for (position, &i) in indices.iter().enumerate() {
            if position % 4096 == 0 {
                check_cancel(cancel)?;
            }
            rows.push(self.rows[i].clone());
        }
        Ok(Self {
            columns: self.columns.clone(),
            rows,
        })
    }

    /// Returns a new dataset containing only the listed columns.
    pub fn subset_columns(&self, indices: &[usize]) -> Self {
        self.subset_columns_with_cancel(indices, None)
            .unwrap_or_else(|_| self.clone())
    }

    /// Cancellable column subsetting (checks every 4096 rows and columns).
    pub(crate) fn subset_columns_with_cancel(
        &self,
        indices: &[usize],
        cancel: Option<&AtomicBool>,
    ) -> Result<Self> {
        check_cancel(cancel)?;
        let mut columns = Vec::with_capacity(indices.len());
        for (position, &i) in indices.iter().enumerate() {
            if position % 4096 == 0 {
                check_cancel(cancel)?;
            }
            columns.push(self.columns[i].clone());
        }
        let mut rows = Vec::with_capacity(self.rows.len());
        for (row_index, row) in self.rows.iter().enumerate() {
            if row_index % 4096 == 0 {
                check_cancel(cancel)?;
            }
            rows.push(indices.iter().map(|&i| row[i]).collect());
        }
        Ok(Self { columns, rows })
    }

    pub fn means(&self) -> Vec<f64> {
        self.means_with_cancel(None).unwrap_or_default()
    }

    /// Cancellable column means.
    pub(crate) fn means_with_cancel(&self, cancel: Option<&AtomicBool>) -> Result<Vec<f64>> {
        let mut means = Vec::with_capacity(self.n_vars());
        for j in 0..self.n_vars() {
            check_cancel(cancel)?;
            let column = self.column_with_cancel(j, cancel)?;
            means.push(linalg::mean_with_cancel(&column, cancel)?);
        }
        Ok(means)
    }

    pub fn standard_deviations(&self) -> Vec<f64> {
        self.standard_deviations_with_cancel(None)
            .unwrap_or_default()
    }

    /// Cancellable column standard deviations.
    pub(crate) fn standard_deviations_with_cancel(
        &self,
        cancel: Option<&AtomicBool>,
    ) -> Result<Vec<f64>> {
        let mut sds = Vec::with_capacity(self.n_vars());
        for j in 0..self.n_vars() {
            check_cancel(cancel)?;
            let column = self.column_with_cancel(j, cancel)?;
            sds.push(linalg::sd_with_cancel(&column, cancel)?);
        }
        Ok(sds)
    }

    /// Standardises every column to mean zero and sample standard deviation one.
    /// Constant columns become all zero rather than NaN.
    pub fn standardize(&self) -> Self {
        self.standardize_with_cancel(None)
            .unwrap_or_else(|_| self.clone())
    }

    /// Cancellable standardisation (checks per column and every 4096 rows).
    pub(crate) fn standardize_with_cancel(&self, cancel: Option<&AtomicBool>) -> Result<Self> {
        let means = self.means_with_cancel(cancel)?;
        let sds = self.standard_deviations_with_cancel(cancel)?;
        let mut rows = Vec::with_capacity(self.rows.len());
        for (index, row) in self.rows.iter().enumerate() {
            if index % 4096 == 0 {
                check_cancel(cancel)?;
            }
            rows.push(
                row.iter()
                    .enumerate()
                    .map(|(j, value)| {
                        if sds[j] > 0.0 {
                            (value - means[j]) / sds[j]
                        } else {
                            0.0
                        }
                    })
                    .collect(),
            );
        }
        Ok(Self {
            columns: self.columns.clone(),
            rows,
        })
    }

    /// Pearson correlation matrix of all columns.
    pub fn correlation_matrix(&self) -> Vec<Vec<f64>> {
        self.correlation_matrix_with_cancel(None)
            .unwrap_or_default()
    }

    /// Cancellable Pearson correlation matrix of all columns.
    pub(crate) fn correlation_matrix_with_cancel(
        &self,
        cancel: Option<&AtomicBool>,
    ) -> Result<Vec<Vec<f64>>> {
        let mut columns = Vec::with_capacity(self.n_vars());
        for j in 0..self.n_vars() {
            check_cancel(cancel)?;
            columns.push(self.column_with_cancel(j, cancel)?);
        }
        linalg::correlation_matrix_with_cancel(&columns, cancel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_ragged_rows() {
        let error = Dataset::new(vec!["a".into(), "b".into()], vec![vec![1.0]]).unwrap_err();
        assert!(matches!(error, PlsError::RaggedRow(0, 1, 2)));
    }

    #[test]
    fn standardizes_columns() {
        let dataset = Dataset::new(
            vec!["a".into(), "b".into()],
            vec![vec![1.0, 5.0], vec![2.0, 5.0], vec![3.0, 5.0]],
        )
        .unwrap();
        let z = dataset.standardize();
        assert!((z.column(0).iter().sum::<f64>()).abs() < 1e-12);
        assert!((z.column(1).iter().sum::<f64>()).abs() < 1e-12);
    }

    #[test]
    fn cancellable_column_and_subsets_match_wrappers() {
        let n = 5000usize;
        let rows: Vec<Vec<f64>> = (0..n).map(|i| vec![i as f64, (i as f64) * 0.5]).collect();
        let dataset = Dataset::new(vec!["a".into(), "b".into()], rows).unwrap();
        let row_indices: Vec<usize> = (0..n).rev().take(4500).collect();

        assert_eq!(
            dataset.column_with_cancel(0, None).unwrap(),
            dataset.column(0)
        );
        assert_eq!(
            dataset.column_with_cancel(1, None).unwrap(),
            dataset.column(1)
        );
        assert_eq!(
            dataset
                .subset_rows_with_cancel(&row_indices, None)
                .unwrap()
                .rows,
            dataset.subset_rows(&row_indices).rows
        );
        let subset = dataset.subset_columns_with_cancel(&[1], None).unwrap();
        let legacy = dataset.subset_columns(&[1]);
        assert_eq!(subset.columns, legacy.columns);
        assert_eq!(subset.rows, legacy.rows);

        let cancel = AtomicBool::new(true);
        assert!(matches!(
            dataset.column_with_cancel(0, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            dataset.subset_rows_with_cancel(&row_indices, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            dataset.subset_columns_with_cancel(&[1], Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        let active = AtomicBool::new(false);
        assert_eq!(
            dataset.column_with_cancel(0, Some(&active)).unwrap(),
            dataset.column(0)
        );
    }
}
