//! Small dense linear algebra helpers.
//!
//! PLS models are small (tens of indicators), so a straightforward Gaussian
//! elimination is preferable to pulling a large matrix dependency into the
//! core crate.

use std::sync::atomic::AtomicBool;

use crate::error::{Result, check_cancel};

/// Row stride for cooperative cancellation checks inside O(n) kernels.
const CANCEL_CHECK_STRIDE: usize = 4096;

pub fn mean(values: &[f64]) -> f64 {
    mean_with_cancel(values, None).unwrap_or(0.0)
}

/// Cancellable mean (checks the flag every 4096 values).
pub(crate) fn mean_with_cancel(values: &[f64], cancel: Option<&AtomicBool>) -> Result<f64> {
    check_cancel(cancel)?;
    let mut sum = 0.0;
    let mut count = 0usize;
    for (index, value) in values.iter().enumerate() {
        if index % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        if value.is_finite() {
            sum += value;
            count += 1;
        }
    }
    Ok(if count == 0 { 0.0 } else { sum / count as f64 })
}

/// Sample variance (n - 1 denominator). Non-finite values are treated as
/// missing and skipped (available-case basis).
pub fn variance(values: &[f64]) -> f64 {
    variance_with_cancel(values, None).unwrap_or(0.0)
}

/// Cancellable sample variance (checks the flag every 4096 values).
pub(crate) fn variance_with_cancel(values: &[f64], cancel: Option<&AtomicBool>) -> Result<f64> {
    check_cancel(cancel)?;
    let mut finite = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        if index % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        if value.is_finite() {
            finite.push(*value);
        }
    }
    if finite.len() < 2 {
        return Ok(0.0);
    }
    let m = mean_with_cancel(&finite, cancel)?;
    let mut sum = 0.0;
    for (index, value) in finite.iter().enumerate() {
        if index % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        sum += (value - m).powi(2);
    }
    Ok(sum / (finite.len() - 1) as f64)
}

pub fn sd(values: &[f64]) -> f64 {
    sd_with_cancel(values, None).unwrap_or(0.0)
}

/// Cancellable standard deviation (checks the flag every 4096 values).
pub(crate) fn sd_with_cancel(values: &[f64], cancel: Option<&AtomicBool>) -> Result<f64> {
    Ok(variance_with_cancel(values, cancel)?.sqrt())
}

/// Covariance over pairwise-complete observations (non-finite values skipped).
pub fn cov(x: &[f64], y: &[f64]) -> f64 {
    cov_with_cancel(x, y, None).unwrap_or(0.0)
}

/// Cancellable covariance kernel (checks the flag every 4096 rows/pairs).
pub(crate) fn cov_with_cancel(x: &[f64], y: &[f64], cancel: Option<&AtomicBool>) -> Result<f64> {
    if x.len() != y.len() {
        return Ok(0.0);
    }
    check_cancel(cancel)?;
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for (index, (a, b)) in x.iter().zip(y).enumerate() {
        if index % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        if a.is_finite() && b.is_finite() {
            pairs.push((*a, *b));
        }
    }
    if pairs.len() < 2 {
        return Ok(0.0);
    }
    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    for (index, (a, b)) in pairs.iter().enumerate() {
        if index % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        sum_x += a;
        sum_y += b;
    }
    let mx = sum_x / pairs.len() as f64;
    let my = sum_y / pairs.len() as f64;
    let mut sum_xy = 0.0;
    for (index, (a, b)) in pairs.iter().enumerate() {
        if index % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        sum_xy += (a - mx) * (b - my);
    }
    Ok(sum_xy / (pairs.len() - 1) as f64)
}

/// Correlation over pairwise-complete observations.
pub fn corr(x: &[f64], y: &[f64]) -> f64 {
    corr_with_cancel(x, y, None).unwrap_or(0.0)
}

/// Cancellable correlation kernel (checks the flag every 4096 rows/pairs).
pub(crate) fn corr_with_cancel(x: &[f64], y: &[f64], cancel: Option<&AtomicBool>) -> Result<f64> {
    if x.len() != y.len() {
        return Ok(0.0);
    }
    check_cancel(cancel)?;
    let mut pairs: Vec<(f64, f64)> = Vec::new();
    for (index, (a, b)) in x.iter().zip(y).enumerate() {
        if index % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        if a.is_finite() && b.is_finite() {
            pairs.push((*a, *b));
        }
    }
    if pairs.len() < 2 {
        return Ok(0.0);
    }
    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    for (index, (a, b)) in pairs.iter().enumerate() {
        if index % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        sum_x += a;
        sum_y += b;
    }
    let n = pairs.len() as f64;
    let mx = sum_x / n;
    let my = sum_y / n;
    let mut sxy = 0.0;
    let mut sxx = 0.0;
    let mut syy = 0.0;
    for (index, (a, b)) in pairs.iter().enumerate() {
        if index % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        let dx = a - mx;
        let dy = b - my;
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    let denominator = (sxx * syy).sqrt();
    Ok(if denominator <= 1e-15 {
        0.0
    } else {
        (sxy / denominator).clamp(-1.0, 1.0)
    })
}

pub fn correlation_matrix(columns: &[Vec<f64>]) -> Vec<Vec<f64>> {
    correlation_matrix_with_cancel(columns, None).unwrap_or_default()
}

/// Cancellable correlation matrix (checks the flag per column pair/row chunk).
pub(crate) fn correlation_matrix_with_cancel(
    columns: &[Vec<f64>],
    cancel: Option<&AtomicBool>,
) -> Result<Vec<Vec<f64>>> {
    let k = columns.len();
    let mut matrix = vec![vec![0.0; k]; k];
    for i in 0..k {
        crate::error::check_cancel(cancel)?;
        matrix[i][i] = 1.0;
        for j in (i + 1)..k {
            let value = corr_with_cancel(&columns[i], &columns[j], cancel)?;
            matrix[i][j] = value;
            matrix[j][i] = value;
        }
    }
    Ok(matrix)
}

pub fn dot(x: &[f64], y: &[f64]) -> f64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}

/// Solves A x = b with partial-pivoted Gaussian elimination.
pub fn solve(a: Vec<Vec<f64>>, b: Vec<f64>) -> Option<Vec<f64>> {
    solve_with_cancel(a, b, None).unwrap_or(None)
}

/// Cancellable linear solve (checks the flag at start and per elimination column).
pub(crate) fn solve_with_cancel(
    mut a: Vec<Vec<f64>>,
    mut b: Vec<f64>,
    cancel: Option<&AtomicBool>,
) -> Result<Option<Vec<f64>>> {
    check_cancel(cancel)?;
    let n = a.len();
    if n == 0 || b.len() != n {
        return Ok(None);
    }
    for row in &a {
        if row.len() != n {
            return Ok(None);
        }
    }

    for column in 0..n {
        check_cancel(cancel)?;
        let mut pivot = column;
        for row in (column + 1)..n {
            if a[row][column].abs() > a[pivot][column].abs() {
                pivot = row;
            }
        }
        if a[pivot][column].abs() < 1e-14 {
            return Ok(None);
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
    Ok(Some(b))
}

/// Inverts a square matrix with Gauss-Jordan elimination.
pub fn inverse(matrix: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    inverse_with_cancel(matrix, None).unwrap_or(None)
}

/// Cancellable matrix inverse (checks the flag at start and per elimination column).
pub(crate) fn inverse_with_cancel(
    matrix: &[Vec<f64>],
    cancel: Option<&AtomicBool>,
) -> Result<Option<Vec<Vec<f64>>>> {
    check_cancel(cancel)?;
    let n = matrix.len();
    if n == 0 {
        return Ok(None);
    }
    let mut augmented = vec![vec![0.0; 2 * n]; n];
    for row in 0..n {
        if matrix[row].len() != n {
            return Ok(None);
        }
        augmented[row][..n].copy_from_slice(&matrix[row]);
        augmented[row][n + row] = 1.0;
    }

    for column in 0..n {
        check_cancel(cancel)?;
        let mut pivot = column;
        for row in (column + 1)..n {
            if augmented[row][column].abs() > augmented[pivot][column].abs() {
                pivot = row;
            }
        }
        if augmented[pivot][column].abs() < 1e-14 {
            return Ok(None);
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

    Ok(Some(
        augmented.into_iter().map(|row| row[n..].to_vec()).collect(),
    ))
}

/// Ordinary least squares without an intercept.
///
/// The regression is computed from the normal equations; inputs are expected to
/// be centred already, which is the case for standardised PLS scores. Rows with
/// a non-finite outcome or predictor are skipped (available-case / pairwise
/// deletion basis).
pub fn ols(y: &[f64], predictors: &[Vec<f64>]) -> Option<Vec<f64>> {
    ols_with_cancel(y, predictors, None).unwrap_or(None)
}

/// Cancellable OLS without an intercept (checks the flag every 4096 rows).
pub(crate) fn ols_with_cancel(
    y: &[f64],
    predictors: &[Vec<f64>],
    cancel: Option<&AtomicBool>,
) -> Result<Option<Vec<f64>>> {
    let k = predictors.len();
    if k == 0 {
        return Ok(Some(Vec::new()));
    }
    if y.len() != predictors[0].len() {
        return Ok(None);
    }
    check_cancel(cancel)?;
    let mut xtx = vec![vec![0.0; k]; k];
    let mut xty = vec![0.0; k];
    for row in 0..y.len() {
        if row % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        if !y[row].is_finite()
            || predictors
                .iter()
                .any(|column| !column.get(row).copied().unwrap_or(f64::NAN).is_finite())
        {
            continue;
        }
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
    solve_with_cancel(xtx, xty, cancel)
}

/// Ordinary least squares without an intercept using pairwise-complete
/// (available-case) normal equations.
///
/// Unlike [`ols`], which drops a row if any predictor is missing, each entry of
/// `X'X` uses every row where the two predictors are both observed and each
/// entry of `X'y` uses every row where that predictor and the outcome are both
/// observed. This mirrors the pairwise-deletion semantics of PLS-SEM software
/// for formative (Mode B) blocks with missing indicator cells.
pub fn ols_pairwise(y: &[f64], predictors: &[Vec<f64>]) -> Option<Vec<f64>> {
    ols_pairwise_with_cancel(y, predictors, None).unwrap_or(None)
}

/// Cancellable pairwise-complete OLS (checks the flag every 4096 rows).
pub(crate) fn ols_pairwise_with_cancel(
    y: &[f64],
    predictors: &[Vec<f64>],
    cancel: Option<&AtomicBool>,
) -> Result<Option<Vec<f64>>> {
    let k = predictors.len();
    if k == 0 {
        return Ok(Some(Vec::new()));
    }
    if predictors.iter().any(|column| column.len() != y.len()) {
        return Ok(None);
    }
    check_cancel(cancel)?;
    let mut xtx = vec![vec![0.0; k]; k];
    let mut xty = vec![0.0; k];
    for a in 0..k {
        for b in a..k {
            let mut sum = 0.0;
            for row in 0..y.len() {
                if row % CANCEL_CHECK_STRIDE == 0 {
                    check_cancel(cancel)?;
                }
                let left = predictors[a][row];
                let right = predictors[b][row];
                if left.is_finite() && right.is_finite() {
                    sum += left * right;
                }
            }
            xtx[a][b] = sum;
            xtx[b][a] = sum;
        }
        let mut sum = 0.0;
        for row in 0..y.len() {
            if row % CANCEL_CHECK_STRIDE == 0 {
                check_cancel(cancel)?;
            }
            let x = predictors[a][row];
            let target = y[row];
            if x.is_finite() && target.is_finite() {
                sum += x * target;
            }
        }
        xty[a] = sum;
    }
    solve_with_cancel(xtx, xty, cancel)
}

/// Determinant of a square matrix via partial-pivoted Gaussian elimination.
pub fn determinant(matrix: &[Vec<f64>]) -> Option<f64> {
    determinant_with_cancel(matrix, None).unwrap_or(None)
}

/// Cancellable determinant (checks the flag at start and per elimination column).
pub(crate) fn determinant_with_cancel(
    matrix: &[Vec<f64>],
    cancel: Option<&AtomicBool>,
) -> Result<Option<f64>> {
    check_cancel(cancel)?;
    let n = matrix.len();
    if n == 0 {
        return Ok(Some(1.0));
    }
    let mut a = matrix.to_vec();
    for row in &a {
        if row.len() != n {
            return Ok(None);
        }
    }
    let mut det = 1.0;
    for column in 0..n {
        check_cancel(cancel)?;
        let mut pivot = column;
        for row in (column + 1)..n {
            if a[row][column].abs() > a[pivot][column].abs() {
                pivot = row;
            }
        }
        if a[pivot][column].abs() < 1e-15 {
            return Ok(Some(0.0));
        }
        if pivot != column {
            a.swap(column, pivot);
            det = -det;
        }
        let divisor = a[column][column];
        det *= divisor;
        for row in (column + 1)..n {
            let factor = a[row][column] / divisor;
            for entry in column..n {
                a[row][entry] -= factor * a[column][entry];
            }
        }
    }
    Ok(Some(det))
}

/// Eigenvalues of a real symmetric matrix using cyclic Jacobi rotations.
pub fn symmetric_eigenvalues(matrix: &[Vec<f64>]) -> Option<Vec<f64>> {
    symmetric_eigenvalues_with_cancel(matrix, None).unwrap_or(None)
}

/// Cancellable symmetric eigenvalues (checks the flag per sweep and rotation).
pub(crate) fn symmetric_eigenvalues_with_cancel(
    matrix: &[Vec<f64>],
    cancel: Option<&AtomicBool>,
) -> Result<Option<Vec<f64>>> {
    check_cancel(cancel)?;
    let n = matrix.len();
    if n == 0 {
        return Ok(Some(Vec::new()));
    }
    for row in matrix {
        if row.len() != n {
            return Ok(None);
        }
    }
    let mut a = matrix.to_vec();
    for _sweep in 0..100 {
        check_cancel(cancel)?;
        let mut off: f64 = 0.0;
        for i in 0..n {
            for j in (i + 1)..n {
                off = off.max(a[i][j].abs());
            }
        }
        if off < 1e-12 {
            break;
        }
        for p in 0..n {
            for q in (p + 1)..n {
                check_cancel(cancel)?;
                let apq = a[p][q];
                if apq.abs() < 1e-15 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * apq);
                let t = if theta >= 0.0 {
                    1.0 / (theta + (1.0 + theta * theta).sqrt())
                } else {
                    -1.0 / (-theta + (1.0 + theta * theta).sqrt())
                };
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = t * c;
                for k in 0..n {
                    let akp = a[k][p];
                    let akq = a[k][q];
                    a[k][p] = c * akp - s * akq;
                    a[k][q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let apk = a[p][k];
                    let aqk = a[q][k];
                    a[p][k] = c * apk - s * aqk;
                    a[q][k] = s * apk + c * aqk;
                }
            }
        }
    }
    Ok(Some((0..n).map(|i| a[i][i]).collect()))
}

/// Cholesky factor L for a symmetric positive-definite matrix S = L L^T.
pub fn cholesky(matrix: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    cholesky_with_cancel(matrix, None).unwrap_or(None)
}

/// Cancellable Cholesky factorisation (checks the flag per row). Public
/// additive variant; the legacy `cholesky` wrapper calls it with `None`.
pub fn cholesky_with_cancel(
    matrix: &[Vec<f64>],
    cancel: Option<&AtomicBool>,
) -> Result<Option<Vec<Vec<f64>>>> {
    check_cancel(cancel)?;
    let n = matrix.len();
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        check_cancel(cancel)?;
        if matrix[i].len() != n {
            return Ok(None);
        }
        for j in 0..=i {
            let mut sum = matrix[i][j];
            for k in 0..j {
                sum -= l[i][k] * l[j][k];
            }
            if i == j {
                if sum <= 1e-15 {
                    return Ok(None);
                }
                l[i][j] = sum.sqrt();
            } else {
                l[i][j] = sum / l[j][j];
            }
        }
    }
    Ok(Some(l))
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
    r_squared_with_cancel(y, predicted, None).unwrap_or(0.0)
}

/// Cancellable R² (checks the flag every 4096 rows).
pub(crate) fn r_squared_with_cancel(
    y: &[f64],
    predicted: &[f64],
    cancel: Option<&AtomicBool>,
) -> Result<f64> {
    check_cancel(cancel)?;
    let mut total = 0.0;
    let mut residual = 0.0;
    for (index, (actual, estimate)) in y.iter().zip(predicted).enumerate() {
        if index % CANCEL_CHECK_STRIDE == 0 {
            check_cancel(cancel)?;
        }
        if actual.is_finite() && estimate.is_finite() {
            total += actual * actual;
            residual += (actual - estimate).powi(2);
        }
    }
    if total <= 0.0 {
        return Ok(0.0);
    }
    Ok(1.0 - residual / total)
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

    #[test]
    fn determinant_and_symmetric_eigenvalues_work() {
        let a = vec![vec![4.0, 1.0], vec![1.0, 3.0]];
        assert!((determinant(&a).unwrap() - 11.0).abs() < 1e-12);
        let mut values = symmetric_eigenvalues(&a).unwrap();
        values.sort_by(|x, y| x.total_cmp(y));
        assert!((values[0] - (3.5 - 1.25_f64.sqrt())).abs() < 1e-9);
        assert!((values[1] - (3.5 + 1.25_f64.sqrt())).abs() < 1e-9);
        let l = cholesky(&a).unwrap();
        assert!((l[0][0] * l[0][0] - 4.0).abs() < 1e-12);
    }

    #[test]
    fn ols_pairwise_matches_hand_computed_normal_equations() {
        let y = [1.0, 2.0, f64::NAN, 4.0];
        let x1 = [1.0, f64::NAN, 3.0, 4.0];
        let x2 = [f64::NAN, 2.0, 2.0, 4.0];
        let beta = ols_pairwise(&y, &[x1.to_vec(), x2.to_vec()]).unwrap();
        // X'X = [[26, 22], [22, 24]], X'y = [17, 20].
        assert!((beta[0] + 32.0 / 140.0).abs() < 1e-12, "b1={}", beta[0]);
        assert!((beta[1] - 146.0 / 140.0).abs() < 1e-12, "b2={}", beta[1]);
        // Listwise deletion drops all rows here (every row has a missing cell).
        assert!(ols(&y, &[x1.to_vec(), x2.to_vec()]).is_none());
    }

    #[test]
    fn pairwise_cov_and_corr_skip_only_missing_pairs() {
        let x = [1.0, f64::NAN, 3.0, 4.0];
        let y = [2.0, 5.0, 6.0, 8.0];
        // Pairwise pairs: (1,2), (3,6), (4,8); sample cov = 14/3, corr = 1.
        let cov = cov(&x, &y);
        let corr = corr(&x, &y);
        assert!((cov - 14.0 / 3.0).abs() < 1e-12, "cov={cov}");
        assert!((corr - 1.0).abs() < 1e-12, "corr={corr}");
    }

    #[test]
    fn cancellable_kernels_match_wrappers_and_propagate_cancel() {
        use crate::error::PlsError;
        use std::sync::atomic::{AtomicBool, Ordering};

        // 6000 rows crosses the 4096-row cancellation check stride.
        let n = 6000usize;
        let x: Vec<f64> = (0..n).map(|i| (i as f64 * 0.37).sin()).collect();
        let y: Vec<f64> = (0..n).map(|i| (i as f64 * 0.11).cos()).collect();
        let z: Vec<f64> = (0..n).map(|i| ((i % 7) as f64) * 0.5 - 1.5).collect();
        let cancel = AtomicBool::new(false);
        assert_eq!(cov_with_cancel(&x, &y, Some(&cancel)).unwrap(), cov(&x, &y));
        assert_eq!(
            corr_with_cancel(&x, &y, Some(&cancel)).unwrap(),
            corr(&x, &y)
        );
        let predictors = [x.clone(), z.clone()];
        assert_eq!(
            ols_with_cancel(&y, &predictors, Some(&cancel)).unwrap(),
            ols(&y, &predictors)
        );
        assert_eq!(
            ols_pairwise_with_cancel(&y, &predictors, Some(&cancel)).unwrap(),
            ols_pairwise(&y, &predictors)
        );

        cancel.store(true, Ordering::SeqCst);
        assert!(matches!(
            cov_with_cancel(&x, &y, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            corr_with_cancel(&x, &y, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            ols_with_cancel(&y, &predictors, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            ols_pairwise_with_cancel(&y, &predictors, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
    }

    #[test]
    fn cancellable_mean_variance_sd_and_matrix_kernels_match_wrappers() {
        use crate::error::PlsError;
        use std::sync::atomic::{AtomicBool, Ordering};

        let n = 6000usize;
        let x: Vec<f64> = (0..n)
            .map(|i| (i as f64 * 0.13).sin() * 2.5 + 0.4)
            .collect();
        let predicted: Vec<f64> = (0..n).map(|i| (i as f64 * 0.13).sin() * 2.1).collect();
        let cancel = AtomicBool::new(false);
        assert_eq!(mean_with_cancel(&x, Some(&cancel)).unwrap(), mean(&x));
        assert_eq!(
            variance_with_cancel(&x, Some(&cancel)).unwrap(),
            variance(&x)
        );
        assert_eq!(sd_with_cancel(&x, Some(&cancel)).unwrap(), sd(&x));
        assert_eq!(
            r_squared_with_cancel(&x, &predicted, Some(&cancel)).unwrap(),
            r_squared(&x, &predicted)
        );
        let system = vec![
            vec![4.0, 1.0, 0.0],
            vec![1.0, 3.0, 0.5],
            vec![0.0, 0.5, 2.0],
        ];
        let rhs = vec![1.0, 2.0, 3.0];
        assert_eq!(
            solve_with_cancel(system.clone(), rhs.clone(), Some(&cancel)).unwrap(),
            solve(system.clone(), rhs.clone())
        );
        assert_eq!(
            inverse_with_cancel(&system, Some(&cancel)).unwrap(),
            inverse(&system)
        );
        assert_eq!(
            determinant_with_cancel(&system, Some(&cancel)).unwrap(),
            determinant(&system)
        );
        assert_eq!(
            symmetric_eigenvalues_with_cancel(&system, Some(&cancel)).unwrap(),
            symmetric_eigenvalues(&system)
        );
        assert_eq!(
            cholesky_with_cancel(&system, Some(&cancel)).unwrap(),
            cholesky(&system)
        );

        cancel.store(true, Ordering::SeqCst);
        assert!(matches!(
            mean_with_cancel(&x, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            variance_with_cancel(&x, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            sd_with_cancel(&x, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            r_squared_with_cancel(&x, &predicted, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            solve_with_cancel(system.clone(), rhs, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            inverse_with_cancel(&system, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            determinant_with_cancel(&system, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            symmetric_eigenvalues_with_cancel(&system, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
        assert!(matches!(
            cholesky_with_cancel(&system, Some(&cancel)),
            Err(PlsError::Cancelled)
        ));
    }
}
