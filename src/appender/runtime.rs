use std::{borrow::Cow, mem};

use crate::{
    Appender, Format,
    appender::{CLEAR_SEQUENCE, Finish, load_reset_sequence, write_format},
};

#[derive(Default)]
pub struct Runtime<'a> {
    lit: &'a str,
    inner: String,
    clean: bool,
    start: usize,
    buffer: String,
    values: Vec<(String, Cow<'static, str>)>,
}

impl Appender for Runtime<'_> {
    fn append(&mut self, f: Format) {
        self.inner += &self.lit[self.start..f.range.start];
        self.start = f.range.end;
        let reset_sequence = load_reset_sequence(&f, &mut self.clean);
        self.append_special(Some(reset_sequence));
        write_format(f, &mut self.buffer);
        self.append_special(None);
    }

    fn finish(mut self) -> Finish {
        self.inner += &self.lit[self.start..];
        self.clean
            .then(|| self.append_special(Some(CLEAR_SEQUENCE)));
        Finish {
            literal: self.inner,
            values: Some(self.values),
        }
    }
}

impl<'a> Runtime<'a> {
    fn append_special(&mut self, cow: Option<&'static str>) {
        let ident = format!("__colored_macro__var__{}", self.values.len());
        self.inner += &format!("{{{ident}}}");
        self.values.push((
            ident,
            match cow {
                Some(cow) => cow.into(),
                None => mem::take(&mut self.buffer).into(),
            },
        ));
    }
}

pub fn new<'a>(lit: &'a str) -> Runtime<'a> {
    let mut this = Runtime {
        lit,
        ..Default::default()
    };
    this.append_special(Some(CLEAR_SEQUENCE));
    this
}
