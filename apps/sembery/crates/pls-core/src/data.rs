use serde::{Deserialize, Serialize};

use crate::error::{PlsError, Result};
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
        self.rows.iter().map(|row| row[index]).collect()
    }

    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|column| column == name)
    }

    /// Returns a new dataset containing only the listed rows.
    pub fn subset_rows(&self, indices: &[usize]) -> Self {
        Self {
            columns: self.columns.clone(),
            rows: indices.iter().map(|&i| self.rows[i].clone()).collect(),
        }
    }

    /// Returns a new dataset containing only the listed columns.
    pub fn subset_columns(&self, indices: &[usize]) -> Self {
        Self {
            columns: indices.iter().map(|&i| self.columns[i].clone()).collect(),
            rows: self
                .rows
                .iter()
                .map(|row| indices.iter().map(|&i| row[i]).collect())
                .collect(),
        }
    }

    pub fn means(&self) -> Vec<f64> {
        (0..self.n_vars())
            .map(|j| linalg::mean(&self.column(j)))
            .collect()
    }

    pub fn standard_deviations(&self) -> Vec<f64> {
        (0..self.n_vars())
            .map(|j| linalg::sd(&self.column(j)))
            .collect()
    }

    /// Standardises every column to mean zero and sample standard deviation one.
    /// Constant columns become all zero rather than NaN.
    pub fn standardize(&self) -> Self {
        let means = self.means();
        let sds = self.standard_deviations();
        let rows = self
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .map(|(j, value)| {
                        if sds[j] > 0.0 {
                            (value - means[j]) / sds[j]
                        } else {
                            0.0
                        }
                    })
                    .collect()
            })
            .collect();
        Self {
            columns: self.columns.clone(),
            rows,
        }
    }

    /// Pearson correlation matrix of all columns.
    pub fn correlation_matrix(&self) -> Vec<Vec<f64>> {
        let columns: Vec<Vec<f64>> = (0..self.n_vars()).map(|j| self.column(j)).collect();
        linalg::correlation_matrix(&columns)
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
}
