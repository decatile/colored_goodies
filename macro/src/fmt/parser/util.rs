use std::{cell::LazyCell, collections::HashMap, fmt::Write, str::FromStr};

use colored::Color;

use crate::fmt::RawFormat;

use super::Result;

const STYLES: LazyCell<HashMap<&'static str, char>> = LazyCell::new(|| {
    HashMap::from_iter([
        ("bold", '1'),
        ("dimmed", '2'),
        ("underline", '4'),
        ("reversed", '7'),
        ("italic", '3'),
        ("blink", '5'),
        ("hidden", '8'),
        ("strikethrough", '9'),
    ])
});

fn style_acceptable_pairs_error<T>() -> Result<T> {
    let mut result = String::from("Invalid style tag. Acceptable values: {\n");
    for (key, value) in STYLES.iter() {
        write!(result, "  {key} -> {value},\n").unwrap();
    }
    result.replace_range(result.len() - 2.., "\n}");
    Err(result.into())
}

pub fn style_tag(tag: &str) -> Result<char> {
    match STYLES.get(tag) {
        Some(c) => Ok(*c),
        None => style_acceptable_pairs_error(),
    }
}

pub fn style_code(code: &str) -> Result<char> {
    let char = code.chars().next().unwrap();
    if STYLES.values().any(|&c| c == char) {
        Ok(char)
    } else {
        // Probably impossible ([1-9] regex in logos)
        style_acceptable_pairs_error()
    }
}

pub fn color_tag(tag: &str) -> Result<Color> {
    Color::from_str(&tag).map_err(|_| "Invalid color tag. For acceptable values see `colored::color::<Color as FromStr>::from_str`.".into())
}

pub fn true_color(hex: &str) -> Color {
    Color::TrueColor {
        r: u8::from_str_radix(&hex[0..2], 16).unwrap(),
        g: u8::from_str_radix(&hex[2..4], 16).unwrap(),
        b: u8::from_str_radix(&hex[4..6], 16).unwrap(),
    }
}

#[derive(Default)]
pub struct RawFormatBuilder {
    inner: RawFormat,
    set: usize,
    unset: usize,
}

impl RawFormatBuilder {
    pub fn fg(&mut self, color: Option<Color>) {
        if color.is_some() {
            self.inner.fg = color;
        }
    }

    pub fn bg(&mut self, color: Option<Color>) {
        if color.is_some() {
            self.inner.bg = color;
            self.set = 1;
        } else {
            self.unset = 1;
        }
    }

    pub fn style(&mut self, style: Option<char>) {
        if style.is_some() {
            self.inner.style = style;
            self.set = 2;
        } else {
            self.unset = 2;
        }
    }

    pub fn end(self) -> Result<Option<RawFormat>> {
        if self.set < self.unset {
            return Err("Consider using shorthand {c.}".into());
        }
        Ok(Some(self.inner))
    }
}
