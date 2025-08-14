use crate::{
    Error, Result,
    fmt::{Format, parser},
};
use std::{ops::Range, str::CharIndices};

pub struct Iter<'a> {
    literal: &'a str,
    iterator: CharIndices<'a>,
    open: Option<usize>,
}

impl Iterator for Iter<'_> {
    type Item = Result<Format>;

    fn next(&mut self) -> Option<Self::Item> {
        fn fail(err: Error, range: Range<usize>) -> Option<Result<Format>> {
            Some(Err(format!("{} at {:?}", err, range).into()))
        }

        for (index, ch) in &mut self.iterator {
            match ch {
                '{' => self.open = Some(index),
                '}' if self.open.is_some() => {
                    let range = self.open.take().unwrap()..index + 1;
                    match parser::parse(&self.literal[range.clone()]) {
                        Ok(Some(raw)) => return Some(Ok(raw.with_range(range))),
                        Err(err) => return fail(err, range),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        self.open
            .and_then(|n| fail("Curly brace is not closed".into(), n..self.literal.len()))
    }
}

pub fn iter<'a>(value: &'a str) -> Iter<'a> {
    Iter {
        literal: value,
        iterator: value.char_indices(),
        open: None,
    }
}
