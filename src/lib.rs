#![no_std]
#![forbid(unsafe_code)]
//! Checked finite mathematical operations over bounded exact integer and rational data.
//!
//! Fallible arithmetic returns errors on invalid inputs or intermediate
//! overflow. This is not a floating-point interval library or a formally
//! verified Rust implementation.

pub mod basis;
pub mod block;
pub mod certificate;
pub mod energy;
pub mod gram;
pub mod interval;
pub mod matrix;
pub mod numeric;
pub mod polynomial;
pub mod rational;
pub mod schur;
pub mod tree;

mod error;
pub use error::Error;
