//! Principal component analysis.

use crate::data::Dataset;
use crate::error::{PlsError, Result};
use crate::linalg;

/// Result of a principal component analysis on the correlation matrix.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct PcaResult {
    /// Component labels, `"PC1"`, `"PC2"`, ...
    pub component_names: Vec<String>,
    /// Eigenvalues of the correlation matrix in descending order.
    pub eigenvalues: Vec<f64>,
    /// Variance explained by each component, `eigenvalue / number_of_variables`.
    pub explained_variance: Vec<f64>,
    /// Running sum of [`PcaResult::explained_variance`].
    pub cumulative_variance: Vec<f64>,
    /// Variable loadings, indexed `[component][variable]`.
    pub loadings: Vec<Vec<f64>>,
    /// Component scores, indexed `[component][row]`.
    pub scores: Vec<Vec<f64>>,
    /// Sum of squared loadings per variable over the extracted components.
    pub communalities: Vec<f64>,
}

/// Runs a principal component analysis on the correlation matrix of `dataset`.
///
/// `components` is the number of components to keep; `0` keeps all of them.
/// Every column must have a non-zero standard deviation.
pub fn pca(dataset: &Dataset, components: usize) -> Result<PcaResult> {
    pca_with_cancel(dataset, components, None)
}

pub fn pca_with_cancel(
    dataset: &Dataset,
    components: usize,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<PcaResult> {
    crate::error::check_cancel(cancel)?;
    if dataset.n_obs() == 0 {
        return Err(PlsError::EmptyDataset);
    }
    let k = dataset.n_vars();
    for (index, name) in dataset.columns.iter().enumerate() {
        let column = dataset.column_with_cancel(index, cancel)?;
        if linalg::sd_with_cancel(&column, cancel)? == 0.0 {
            return Err(PlsError::Data(format!("column {name} is constant")));
        }
    }

    let (mut eigenvalues, mut eigenvectors) =
        jacobi_eigen(&dataset.correlation_matrix_with_cancel(cancel)?, cancel)?;

    let mut order: Vec<usize> = (0..k).collect();
    order.sort_by(|&left, &right| eigenvalues[right].total_cmp(&eigenvalues[left]));
    let sorted_values: Vec<f64> = order.iter().map(|&index| eigenvalues[index]).collect();
    let sorted_vectors: Vec<Vec<f64>> = order
        .iter()
        .map(|&index| eigenvectors[index].clone())
        .collect();
    eigenvalues = sorted_values;
    eigenvectors = sorted_vectors;
    for eigenvalue in &mut eigenvalues {
        if *eigenvalue < 1e-12 {
            *eigenvalue = 0.0;
        }
    }

    let n_components = if components == 0 {
        k
    } else {
        components.min(k)
    };

    let standardized = dataset.standardize_with_cancel(cancel)?;
    let mut result = PcaResult {
        component_names: Vec::with_capacity(n_components),
        eigenvalues: Vec::with_capacity(n_components),
        explained_variance: Vec::with_capacity(n_components),
        cumulative_variance: Vec::with_capacity(n_components),
        loadings: Vec::with_capacity(n_components),
        scores: Vec::with_capacity(n_components),
        communalities: vec![0.0; k],
    };

    let mut cumulative = 0.0;
    for component in 0..n_components {
        crate::error::check_cancel(cancel)?;
        let eigenvalue = eigenvalues[component];
        let mut eigenvector = eigenvectors[component].clone();

        // Fix the sign so the largest-magnitude entry is positive.
        let largest = eigenvector
            .iter()
            .enumerate()
            .max_by(|(_, left), (_, right)| left.abs().total_cmp(&right.abs()))
            .map(|(index, _)| index)
            .unwrap_or(0);
        if eigenvector[largest] < 0.0 {
            for value in &mut eigenvector {
                *value = -*value;
            }
        }

        let component_loadings: Vec<f64> = if eigenvalue > 0.0 {
            let scale = eigenvalue.sqrt();
            eigenvector.iter().map(|value| value * scale).collect()
        } else {
            vec![0.0; k]
        };
        for (communality, loading) in result.communalities.iter_mut().zip(&component_loadings) {
            *communality += loading * loading;
        }

        let mut component_scores = Vec::with_capacity(standardized.rows.len());
        for (index, row) in standardized.rows.iter().enumerate() {
            if index % 4096 == 0 {
                crate::error::check_cancel(cancel)?;
            }
            component_scores.push(linalg::dot(row, &eigenvector));
        }

        let explained = eigenvalue / k as f64;
        cumulative += explained;

        result.component_names.push(format!("PC{}", component + 1));
        result.eigenvalues.push(eigenvalue);
        result.explained_variance.push(explained);
        result.cumulative_variance.push(cumulative);
        result.loadings.push(component_loadings);
        result.scores.push(component_scores);
    }

    Ok(result)
}

/// Symmetric Jacobi eigenvalue decomposition.
///
/// Returns the eigenvalues and, for each eigenvalue, its unit-norm
/// eigenvector. The input matrix is left untouched.
fn jacobi_eigen(
    matrix: &[Vec<f64>],
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<(Vec<f64>, Vec<Vec<f64>>)> {
    let n = matrix.len();
    let mut a = matrix.to_vec();
    let mut vectors = linalg::identity(n);

    for _sweep in 0..100 {
        crate::error::check_cancel(cancel)?;
        let largest = a
            .iter()
            .enumerate()
            .flat_map(|(p, row)| row.iter().skip(p + 1))
            .fold(0.0_f64, |largest, value| largest.max(value.abs()));
        if largest < 1e-12 {
            break;
        }

        for p in 0..n {
            for q in (p + 1)..n {
                if a[p][q].abs() <= 1e-12 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = if theta == 0.0 {
                    1.0
                } else {
                    theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt())
                };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;

                // Rotate the rows, then the columns, keeping the matrix symmetric.
                for row in &mut a {
                    let left = row[p];
                    let right = row[q];
                    row[p] = c * left - s * right;
                    row[q] = s * left + c * right;
                }
                let (before, after) = a.split_at_mut(q);
                let row_p = &mut before[p];
                let row_q = &mut after[0];
                for (upper, lower) in row_p.iter_mut().zip(row_q.iter_mut()) {
                    let left = *upper;
                    let right = *lower;
                    *upper = c * left - s * right;
                    *lower = s * left + c * right;
                }
                a[p][q] = 0.0;
                a[q][p] = 0.0;

                for row in &mut vectors {
                    let left = row[p];
                    let right = row[q];
                    row[p] = c * left - s * right;
                    row[q] = s * left + c * right;
                }
            }
        }
    }

    let eigenvalues = (0..n).map(|index| a[index][index]).collect();
    let eigenvectors = (0..n)
        .map(|column| (0..n).map(|row| vectors[row][column]).collect())
        .collect();
    Ok((eigenvalues, eigenvectors))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_column_dataset() -> Dataset {
        Dataset::new(
            vec!["a".into(), "b".into()],
            vec![
                vec![1.0, 2.0],
                vec![2.0, 1.0],
                vec![3.0, 4.0],
                vec![4.0, 3.0],
                vec![5.0, 6.0],
                vec![6.0, 5.0],
            ],
        )
        .unwrap()
    }

    #[test]
    fn identical_columns_share_all_variance() {
        let dataset = Dataset::new(
            vec!["x1".into(), "x2".into()],
            vec![
                vec![1.0, 1.0],
                vec![2.0, 2.0],
                vec![3.0, 3.0],
                vec![4.0, 4.0],
                vec![5.0, 5.0],
            ],
        )
        .unwrap();
        let result = pca(&dataset, 0).unwrap();
        assert!((result.eigenvalues[0] - 2.0).abs() < 1e-10);
        // The eigenvector is (1/sqrt(2), 1/sqrt(2)); loading = eigenvector * sqrt(2).
        assert!((result.loadings[0][0] - 1.0).abs() < 1e-10);
        assert!((result.loadings[0][1] - 1.0).abs() < 1e-10);
        assert!((result.explained_variance[0] - 1.0).abs() < 1e-10);
        assert!((result.communalities[0] - 1.0).abs() < 1e-10);
        assert!((result.communalities[1] - 1.0).abs() < 1e-10);
    }

    #[test]
    fn correlated_block_has_two_components() {
        let result = pca(&two_column_dataset(), 0).unwrap();
        // a and b correlate at ~0.829, so the eigenvalues are ~1.829 and ~0.171.
        assert!(result.eigenvalues[0] > 0.2);
        assert!(result.eigenvalues[1] > 0.1);
        let last = result.cumulative_variance.last().copied().unwrap();
        assert!((last - 1.0).abs() < 1e-10);
    }

    #[test]
    fn component_count_controls_output() {
        let dataset = two_column_dataset();
        let all = pca(&dataset, 0).unwrap();
        assert_eq!(all.component_names.len(), 2);
        assert_eq!(all.eigenvalues.len(), 2);

        let one = pca(&dataset, 1).unwrap();
        assert_eq!(one.component_names.len(), 1);
        assert_eq!(one.eigenvalues.len(), 1);
        assert_eq!(one.loadings.len(), 1);
        assert_eq!(one.scores.len(), 1);
        let score_mean = one.scores[0].iter().sum::<f64>() / one.scores[0].len() as f64;
        assert!(score_mean.abs() < 1e-10);
    }

    #[test]
    fn constant_column_is_rejected() {
        let dataset = Dataset::new(
            vec!["constant".into(), "varying".into()],
            vec![vec![1.0, 1.0], vec![1.0, 2.0], vec![1.0, 3.0]],
        )
        .unwrap();
        let error = pca(&dataset, 1).unwrap_err();
        assert!(matches!(error, PlsError::Data(_)));
    }

    #[test]
    fn empty_dataset_is_rejected() {
        let dataset = Dataset::new(vec!["a".into()], Vec::new()).unwrap();
        assert!(matches!(pca(&dataset, 1), Err(PlsError::EmptyDataset)));
    }
}
