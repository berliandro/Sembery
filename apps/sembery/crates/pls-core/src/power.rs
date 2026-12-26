//! Minimum sample size and post hoc power for PLS-SEM path models.
//!
//! Implements the inverse square root method of Kock and Hadaya (2018):
//! the technically required sample size is the smallest integer that satisfies
//! N > (p_alpha / |beta_min|)^2, where p_alpha combines the critical value for
//! the chosen significance level with the critical value for the chosen power.
//! For alpha = 0.05, power = 0.80 and a one-tailed test, p_alpha = 2.486.

use serde::{Deserialize, Serialize};
use statrs::distribution::{ContinuousCDF, Normal};

use crate::error::{PlsError, Result};

/// Settings for the inverse square root method.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct PowerOptions {
    /// Significance level: 0.01, 0.05 or 0.10.
    pub alpha: f64,
    /// Statistical power, for example 0.80 or 0.85.
    pub power: f64,
    /// Use a two-tailed instead of the default one-tailed test.
    pub two_tailed: bool,
}

impl Default for PowerOptions {
    fn default() -> Self {
        Self {
            alpha: 0.05,
            power: 0.80,
            two_tailed: false,
        }
    }
}

/// Result of a minimum sample size calculation.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct SampleSizeResult {
    /// Absolute smallest path coefficient expected to be significant.
    pub smallest_path: f64,
    /// The resulting constant p_alpha.
    pub critical_constant: f64,
    /// Technically required number of observations.
    pub minimum_sample_size: usize,
}

impl PowerOptions {
    fn validate(&self) -> Result<()> {
        if !(0.0 < self.alpha && self.alpha < 1.0) {
            return Err(PlsError::Data("alpha must be between 0 and 1".to_string()));
        }
        if !(0.0 < self.power && self.power < 1.0) {
            return Err(PlsError::Data("power must be between 0 and 1".to_string()));
        }
        Ok(())
    }

    /// The p_alpha constant used by the inverse square root method.
    pub fn critical_constant(&self) -> Result<f64> {
        self.validate()?;
        let normal = Normal::new(0.0, 1.0)
            .map_err(|error| PlsError::Numerical(format!("normal distribution: {error}")))?;
        let tail = if self.two_tailed {
            self.alpha / 2.0
        } else {
            self.alpha
        };
        Ok(normal.inverse_cdf(1.0 - tail) + normal.inverse_cdf(self.power))
    }
}

/// Minimum sample size for a path coefficient using the inverse square root method.
pub fn minimum_sample_size(smallest_path: f64, options: &PowerOptions) -> Result<SampleSizeResult> {
    minimum_sample_size_with_cancel(smallest_path, options, None)
}

/// Minimum sample size with cooperative cancellation checked before computing.
pub fn minimum_sample_size_with_cancel(
    smallest_path: f64,
    options: &PowerOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<SampleSizeResult> {
    crate::error::check_cancel(cancel)?;
    if !smallest_path.is_finite() || smallest_path == 0.0 {
        return Err(PlsError::Data(
            "smallest path coefficient must be a non-zero number".to_string(),
        ));
    }
    let constant = options.critical_constant()?;
    let value = (constant / smallest_path.abs()).powi(2);
    Ok(SampleSizeResult {
        smallest_path: smallest_path.abs(),
        critical_constant: constant,
        minimum_sample_size: value.ceil() as usize,
    })
}

/// Smallest path coefficient detectable with the given sample size.
pub fn minimum_detectable_effect(sample_size: usize, options: &PowerOptions) -> Result<f64> {
    minimum_detectable_effect_with_cancel(sample_size, options, None)
}

/// Detectable effect with cooperative cancellation checked before computing.
pub fn minimum_detectable_effect_with_cancel(
    sample_size: usize,
    options: &PowerOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    if sample_size == 0 {
        return Err(PlsError::Data("sample size must be positive".to_string()));
    }
    let constant = options.critical_constant()?;
    Ok(constant / (sample_size as f64).sqrt())
}

/// The traditional 10-times rule: ten observations per arrow pointing at a construct.
pub fn ten_times_rule(max_incoming_paths: usize) -> usize {
    10 * max_incoming_paths.max(1)
}

/// Post hoc power for an observed path coefficient and sample size.
///
/// Uses the approximation power = P(Z <= |beta| * sqrt(N) - z_critical).
pub fn post_hoc_power(path: f64, sample_size: usize, options: &PowerOptions) -> Result<f64> {
    post_hoc_power_with_cancel(path, sample_size, options, None)
}

/// Post hoc power with cooperative cancellation checked before computing.
pub fn post_hoc_power_with_cancel(
    path: f64,
    sample_size: usize,
    options: &PowerOptions,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<f64> {
    crate::error::check_cancel(cancel)?;
    let constant = options.critical_constant()?;
    let normal = Normal::new(0.0, 1.0)
        .map_err(|error| PlsError::Numerical(format!("normal distribution: {error}")))?;
    if sample_size == 0 {
        return Err(PlsError::Data("sample size must be positive".to_string()));
    }
    let z_critical = constant - normal.inverse_cdf(options.power);
    Ok(normal.cdf(path.abs() * (sample_size as f64).sqrt() - z_critical))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_kock_hadaya_table() {
        let options = PowerOptions::default();
        let cases = [
            (0.20, 155),
            (0.15, 275),
            (0.10, 619),
            (0.30, 69),
            (0.40, 39),
        ];
        for (path, expected) in cases {
            let result = minimum_sample_size(path, &options).unwrap();
            assert_eq!(result.minimum_sample_size, expected, "path {path}");
        }
    }

    #[test]
    fn critical_constants_match_published_values() {
        let one_tailed = PowerOptions {
            alpha: 0.01,
            ..PowerOptions::default()
        };
        assert!((one_tailed.critical_constant().unwrap() - 3.168).abs() < 0.002);
        let default = PowerOptions::default();
        assert!((default.critical_constant().unwrap() - 2.486).abs() < 0.002);
        let ten_percent = PowerOptions {
            alpha: 0.10,
            ..PowerOptions::default()
        };
        assert!((ten_percent.critical_constant().unwrap() - 2.123).abs() < 0.002);
    }

    #[test]
    fn detectable_effect_inverts_sample_size() {
        let options = PowerOptions::default();
        let effect = minimum_detectable_effect(155, &options).unwrap();
        assert!((effect - 0.20).abs() < 0.002);
        assert_eq!(ten_times_rule(5), 50);
    }

    #[test]
    fn rejects_zero_path() {
        assert!(minimum_sample_size(0.0, &PowerOptions::default()).is_err());
    }
}
