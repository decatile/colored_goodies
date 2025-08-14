mod iter;
mod parser;
use colored::Color;
pub use iter::iter;
use std::ops::Range;

#[derive(Default, Debug)]
struct RawFormat {
    fg: Option<Color>,
    bg: Option<Color>,
    style: Option<char>,
}

impl RawFormat {
    fn with_range(self, range: Range<usize>) -> Format {
        Format {
            fg: self.fg,
            bg: self.bg,
            style: self.style,
            range,
        }
    }

    fn is_empty(&self) -> bool {
        matches!((self.fg, self.bg, self.style), (None, None, None))
    }
}

#[derive(Debug)]
pub struct Format {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub style: Option<char>,
    pub range: Range<usize>,
}

impl Format {
    pub fn is_empty(&self) -> bool {
        matches!((self.fg, self.bg, self.style), (None, None, None))
    }
}
