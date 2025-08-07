use crate::{Appender, Format, appender::Finish};

pub struct Nocolor<'a> {
    lit: &'a str,
    inner: String,
    start: usize,
}

impl Appender for Nocolor<'_> {
    fn append(&mut self, Format { range, .. }: Format) {
        self.inner += &self.lit[self.start..range.start];
        self.start = range.end;
    }

    fn finish(self) -> Finish {
        Finish {
            literal: self.inner + &self.lit[self.start..],
            values: None,
        }
    }
}

pub fn new<'a>(lit: &'a str) -> Nocolor<'a> {
    Nocolor {
        lit,
        inner: String::new(),
        start: 0,
    }
}
