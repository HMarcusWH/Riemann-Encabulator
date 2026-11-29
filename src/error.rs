/// A rejected input or an arithmetic operation outside the supported range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Input sizes or shapes do not agree.
    DimensionMismatch,
    /// The required mathematical domain condition was not satisfied.
    InvalidDomain,
    /// An integer intermediate or a shape product cannot be represented.
    Overflow,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::DimensionMismatch => "dimension mismatch",
            Self::InvalidDomain => "invalid mathematical domain",
            Self::Overflow => "arithmetic overflow",
        })
    }
}

impl core::error::Error for Error {}
