//! Small dense linear algebra helpers.
//!
//! PLS models are small (tens of indicators), so a straightforward Gaussian
//! elimination is preferable to pulling a large matrix dependency into the
//! core crate.

pub fn mean(values: &[f64]) -> f64 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

/// Sample variance (n - 1 denominator).
pub fn variance(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    let m = mean(values);
    values.iter().map(|value| (value - m).powi(2)).sum::<f64>() / (values.len() - 1) as f64
}

pub fn sd(values: &[f64]) -> f64 {
    variance(values).sqrt()
}

pub fn cov(x: &[f64], y: &[f64]) -> f64 {
    if x.len() < 2 || x.len() != y.len() {
        return 0.0;
    }
    let mx = mean(x);
    let my = mean(y);
    x.iter()
        .zip(y)
        .map(|(a, b)| (a - mx) * (b - my))
        .sum::<f64>()
        / (x.len() - 1) as f64
}

pub fn corr(x: &[f64], y: &[f64]) -> f64 {
    let denominator = sd(x) * sd(y);
    if denominator <= 0.0 {
        0.0
    } else {
        cov(x, y) / denominator
    }
}

pub fn correlation_matrix(columns: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let k = columns.len();
    let mut matrix = vec![vec![0.0; k]; k];
    for i in 0..k {
        matrix[i][i] = 1.0;
        for j in (i + 1)..k {
            let value = corr(&columns[i], &columns[j]);
            matrix[i][j] = value;
            matrix[j][i] = value;
        }
    }
    matrix
}

pub fn dot(x: &[f64], y: &[f64]) -> f64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}

/// Solves A x = b with partial-pivoted Gaussian elimination.
pub fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = a.len();
    if n == 0 || b.len() != n {
        return None;
    }
    for row in &a {
        if row.len() != n {
            return None;
        }
    }

    for column in 0..n {
        let mut pivot = column;
        for row in (column + 1)..n {
            if a[row][column].abs() > a[pivot][column].abs() {
                pivot = row;
            }
        }
        if a[pivot][column].abs() < 1e-14 {
            return None;
        }
        if pivot != column {
            a.swap(column, pivot);
            b.swap(column, pivot);
        }

        let divisor = a[column][column];
        for entry in column..n {
            a[column][entry] /= divisor;
        }
        b[column] /= divisor;

        for row in 0..n {
            if row == column {
                continue;
            }
            let factor = a[row][column];
            if factor.abs() < 1e-18 {
                continue;
            }
            for entry in column..n {
                a[row][entry] -= factor * a[column][entry];
            }
            b[row] -= factor * b[column];
        }
    }
    Some(b)
}

/// Inverts a square matrix with Gauss-Jordan elimination.
pub fn inverse(matrix: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = matrix.len();
    if n == 0 {
        return None;
    }
    let mut augmented = vec![vec![0.0; 2 * n]; n];
    for row in 0..n {
        if matrix[row].len() != n {
            return None;
        }
        augmented[row][..n].copy_from_slice(&matrix[row]);
        augmented[row][n + row] = 1.0;
    }

    for column in 0..n {
        let mut pivot = column;
        for row in (column + 1)..n {
            if augmented[row][column].abs() > augmented[pivot][column].abs() {
                pivot = row;
            }
        }
        if augmented[pivot][column].abs() < 1e-14 {
            return None;
        }
        augmented.swap(column, pivot);

        let divisor = augmented[column][column];
        for entry in 0..(2 * n) {
            augmented[column][entry] /= divisor;
        }

        for row in 0..n {
            if row == column {
                continue;
            }
            let factor = augmented[row][column];
            if factor.abs() < 1e-18 {
                continue;
            }
            for entry in 0..(2 * n) {
                augmented[row][entry] -= factor * augmented[column][entry];
            }
        }
    }

    Some(augmented.into_iter().map(|row| row[n..].to_vec()).collect())
}

/// Ordinary least squares without an intercept.
///
/// The regression is computed from the normal equations; inputs are expected to
/// be centred already, which is the case for standardised PLS scores.
pub fn ols(y: &[f64], predictors: &[Vec<f64>]) -> Option<Vec<f64>> {
    let k = predictors.len();
    if k == 0 {
        return Some(Vec::new());
    }
    if y.len() != predictors[0].len() {
        return None;
    }
    let mut xtx = vec![vec![0.0; k]; k];
    let mut xty = vec![0.0; k];
    for row in 0..y.len() {
        for a in 0..k {
            xty[a] += predictors[a][row] * y[row];
            for b in a..k {
                xtx[a][b] += predictors[a][row] * predictors[b][row];
            }
        }
    }
    for a in 0..k {
        for b in 0..a {
            xtx[a][b] = xtx[b][a];
        }
    }
    solve(xtx, xty)
}

pub fn mat_vec(matrix: &[Vec<f64>], vector: &[f64]) -> Vec<f64> {
    matrix.iter().map(|row| dot(row, vector)).collect()
}

pub fn identity(n: usize) -> Vec<Vec<f64>> {
    let mut matrix = vec![vec![0.0; n]; n];
    for (i, row) in matrix.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    matrix
}

/// Coefficient of determination for a model without an intercept.
pub fn r_squared(y: &[f64], predicted: &[f64]) -> f64 {
    let total: f64 = y.iter().map(|value| value * value).sum();
    if total <= 0.0 {
        return 0.0;
    }
    let residual: f64 = y.iter().zip(predicted).map(|(a, b)| (a - b).powi(2)).sum();
    1.0 - residual / total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_linear_system() {
        let solution = solve(vec![vec![2.0, 1.0], vec![1.0, 3.0]], vec![5.0, 10.0]).unwrap();
        assert!((solution[0] - 1.0).abs() < 1e-12);
        assert!((solution[1] - 3.0).abs() < 1e-12);
    }

    #[test]
    fn inverts_matrix() {
        let inverse = inverse(&[vec![4.0, 7.0], vec![2.0, 6.0]]).unwrap();
        assert!((inverse[0][0] - 0.6).abs() < 1e-12);
        assert!((inverse[0][1] + 0.7).abs() < 1e-12);
        assert!((inverse[1][0] + 0.2).abs() < 1e-12);
        assert!((inverse[1][1] - 0.4).abs() < 1e-12);
    }

    #[test]
    fn ols_recovers_line() {
        let x = vec![vec![-1.0, 0.0, 1.0]];
        let y = vec![-2.0, 0.0, 2.0];
        let beta = ols(&y, &x).unwrap();
        assert!((beta[0] - 2.0).abs() < 1e-12);
    }
}
