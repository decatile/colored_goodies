mod bright;
mod default;

#[cfg(feature = "bright")]
pub use bright::parse;
#[cfg(not(feature = "bright"))]
pub use default::parse;

use crate::Result;
use crate::fmt::RawFormat;

type ParseResult = Result<Option<RawFormat>>;
