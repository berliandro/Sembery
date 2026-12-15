// Numeric kernels index several arrays by the same position; iterators would
// make the pivoting and resampling loops harder to follow and easier to break.
#![allow(clippy::needless_range_loop)]

//! Core PLS-SEM estimation engine.
//!
//! The crate is deliberately independent of IO and UI. A caller supplies a
//! Dataset and a ModelSpec, resolves the model against the data, and runs
//! estimate.

pub mod advanced;
pub mod algorithm;
pub mod cbsem;
pub mod copula;
pub mod cta;
pub mod data;
pub mod error;
pub mod fimix;
pub mod gsca;
pub mod higher_order;
pub mod linalg;
pub mod logistic;
pub mod metrics;
pub mod micom;
pub mod model;
pub mod moderation;
pub mod ordpls;
pub mod partials;
pub mod pca;
pub mod pos;
pub mod power;
pub mod process;
pub mod resample;
pub mod weighted;

pub use algorithm::{PlsOptions, PlsResult, WeightingScheme, estimate};
pub use data::Dataset;
pub use error::{PlsError, Result};
pub use model::{ConstructSpec, Mode, ModelSpec, PathSpec, ResolvedModel};
