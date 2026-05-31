//! # lau-fuzzy-logic
//!
//! Fuzzy logic and fuzzy systems — reasoning under uncertainty with degrees of truth.

pub mod membership;
pub mod operations;
pub mod relations;
pub mod linguistic;
pub mod rules;
pub mod inference;
pub mod defuzzification;
pub mod control;
pub mod agent;

pub use membership::*;
pub use operations::*;
pub use relations::*;
pub use linguistic::*;
pub use rules::*;
pub use inference::*;
pub use defuzzification::*;
pub use control::*;
