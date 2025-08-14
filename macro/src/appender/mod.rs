use crate::Format;
use std::borrow::Cow;

#[cfg(any(
    not(any(feature = "comptime", feature = "nocolor", feature = "runtime")),
    all(feature = "comptime", feature = "nocolor"),
    all(feature = "comptime", feature = "runtime"),
    all(feature = "nocolor", feature = "runtime")
))]
compile_error!("Specify exactly one feature of 'comptime', 'nocolor' or 'runtime'");

// #[cfg(feature = "comptime")]
mod comptime;
#[cfg(feature = "comptime")]
pub use comptime::new;
// #[cfg(feature = "nocolor")]
mod nocolor;
#[cfg(feature = "nocolor")]
pub use nocolor::new;
// #[cfg(feature = "runtime")]
mod runtime;
#[cfg(feature = "runtime")]
pub use runtime::new;

pub struct Finish {
    pub literal: String,
    pub values: Option<Vec<(String, Cow<'static, str>)>>,
}

pub trait Appender {
    fn append(&mut self, f: Format);
    fn finish(self) -> Finish;
}

static CLEAR_SEQUENCE: &'static str = "\x1B[0m";

fn write_format(format: Format, string: &mut String) {
    if format.is_empty() {
        return;
    }
    let Format { fg, bg, style, .. } = format;
    let mut written = false;
    if let Some(style) = style {
        string.push(style);
        written = true;
    }
    if let Some(fg) = fg {
        written.then(|| string.push(';'));
        string.push_str(&fg.to_fg_str());
        written = true;
    }
    if let Some(bg) = bg {
        written.then(|| string.push(';'));
        string.push_str(&bg.to_bg_str());
    }
    string.push('m');
}

fn load_reset_sequence(format: &Format, clean: &mut bool) -> &'static str {
    if format.is_empty() {
        if *clean {
            *clean = false;
            CLEAR_SEQUENCE
        } else {
            ""
        }
    } else {
        if *clean {
            "\x1B[0m\x1B["
        } else {
            *clean = true;
            "\x1B["
        }
    }
}
