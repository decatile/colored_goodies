use crate::{
    Appender, Format,
    appender::{CLEAR_SEQUENCE, Finish, load_reset_sequence, write_format},
};

pub struct Comptime<'a> {
    lit: &'a str,
    inner: String,
    clean: bool,
    start: usize,
}

impl Appender for Comptime<'_> {
    fn append(&mut self, f: Format) {
        self.inner += &self.lit[self.start..f.range.start];
        self.start = f.range.end;
        self.inner += load_reset_sequence(&f, &mut self.clean);
        write_format(f, &mut self.inner);
    }

    fn finish(mut self) -> Finish {
        self.inner += &self.lit[self.start..];
        self.clean.then(|| self.inner += CLEAR_SEQUENCE);
        Finish {
            literal: self.inner,
            values: None,
        }
    }
}

pub fn new<'a>(lit: &'a str) -> Comptime<'a> {
    Comptime {
        lit,
        inner: CLEAR_SEQUENCE.into(),
        clean: false,
        start: 0,
    }
}
