use crate::Format;

pub struct Appender<'a> {
    lit: &'a str,
    inner: String,
    clean: bool,
    start: usize,
}

impl<'a> Appender<'a> {
    pub fn new(lit: &'a str) -> Self {
        Self {
            lit,
            inner: if cfg!(not(feature = "no-color")) {
                "\x1B[0m".into()
            } else {
                String::new()
            },
            clean: false,
            start: 0,
        }
    }

    pub fn append(&mut self, f: Format) {
        self.inner += &self.lit[self.start..f.range.start];
        if cfg!(not(feature = "no-color")) {
            self.append_reset_seq(&f);
            let mut written = false;
            if let Some(style) = f.style {
                self.inner.push(style);
                written = true;
            }
            if let Some(fg) = f.fg {
                written.then(|| self.inner.push(';'));
                self.inner += &fg.to_fg_str();
                written = true;
            }
            if let Some(bg) = f.bg {
                written.then(|| self.inner.push(';'));
                self.inner += &bg.to_bg_str();
            }
            self.inner.push('m');
        }
        self.start = f.range.end;
    }

    fn append_reset_seq(&mut self, f: &Format) {
        self.inner += if f.is_empty() {
            self.clean = false;
            "\x1B[0"
        } else {
            if self.clean {
                "\x1B[0m\x1B["
            } else {
                self.clean = true;
                "\x1B["
            }
        }
    }

    pub fn finish(mut self) -> String {
        self.inner += &self.lit[self.start..];
        if cfg!(not(feature = "no-color")) && self.clean {
            self.inner + "\x1B[0m"
        } else {
            self.inner
        }
    }
}
