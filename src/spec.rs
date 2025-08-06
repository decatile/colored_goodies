use std::{ops::Range, str::CharIndices};

use colored::Color;
use logos::{Lexer, Logos};

use crate::SResult;

#[derive(Logos)]
enum Token {
    #[token("{c.")]
    Begin,
    #[token("}")]
    End,
    #[regex("[a-f0-9]{6}"i)]
    Hex,
    #[regex("!?[a-z]+")]
    Tag,
    #[token(".")]
    Period,
}

pub struct ColorSpec {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub range: Range<usize>,
}

struct ColorTerm {
    color: Option<Color>,
    end: bool,
}

impl ColorSpec {
    fn assert_period_or_end(lex: &mut Lexer<Token>) -> SResult<bool> {
        match lex.next() {
            Some(Ok(Token::Period)) => Ok(false),
            Some(Ok(Token::End)) => Ok(true),
            _ => Err("Expected period"),
        }
    }

    fn assert_end(lex: &mut Lexer<Token>) -> SResult<()> {
        match lex.next() {
            Some(Ok(Token::End)) => Ok(()),
            _ => Err("Cannot parse end of spec"),
        }
    }

    fn preprocess_color(lex: &mut Lexer<Token>) -> SResult<Color> {
        if lex.slice().starts_with('!') {
            format!("bright {}", &lex.slice()[1..]).parse()
        } else {
            lex.slice().parse()
        }
        .or(Err("Invalid color tag"))
    }

    fn parse_hex(lex: &mut Lexer<Token>, start: usize) -> SResult<u8> {
        let slice = &lex.slice()[start..start + 2];
        u8::from_str_radix(slice, 16)
            .or_else(|_| Err(format!("Cannot parse '{slice}' into u8").leak() as &_))
    }

    fn parse_fg_color(lex: &mut Lexer<Token>) -> SResult<ColorTerm> {
        match lex.next() {
            Some(Ok(Token::Hex)) => Ok(ColorTerm {
                color: Some(Color::TrueColor {
                    r: Self::parse_hex(lex, 0)?,
                    g: Self::parse_hex(lex, 2)?,
                    b: Self::parse_hex(lex, 4)?,
                }),
                end: Self::assert_period_or_end(lex)?,
            }),
            Some(Ok(Token::Tag)) => Ok(ColorTerm {
                color: Some(Self::preprocess_color(lex)?),
                end: Self::assert_period_or_end(lex)?,
            }),
            Some(Ok(Token::Period)) => Ok(ColorTerm {
                color: None,
                end: false,
            }),
            Some(Ok(Token::End)) => Ok(ColorTerm {
                color: None,
                end: true,
            }),
            _ => Err("Cannot parse foreground color"),
        }
    }

    fn parse_bg_color(lex: &mut Lexer<Token>) -> SResult<Option<Color>> {
        match lex.next() {
            Some(Ok(Token::Hex)) => {
                let r = Self::parse_hex(lex, 0)?;
                let g = Self::parse_hex(lex, 2)?;
                let b = Self::parse_hex(lex, 4)?;
                Self::assert_end(lex)?;
                Ok(Some(Color::TrueColor { r, g, b }))
            }
            Some(Ok(Token::Tag)) => {
                let color = Self::preprocess_color(lex)?;
                Self::assert_end(lex)?;
                Ok(Some(color))
            }
            Some(Ok(Token::End)) => Ok(None),
            _ => Err("Cannot parse background color"),
        }
    }

    pub fn parse(value: &str, range: Range<usize>) -> SResult<Option<Self>> {
        let mut lex = Token::lexer(&value[range.clone()]);
        if !matches!(lex.next(), Some(Ok(Token::Begin))) {
            return Ok(None);
        }
        let fg = match Self::parse_fg_color(&mut lex)? {
            ColorTerm { color, end: false } => color,
            ColorTerm { color, .. } => {
                return Ok(Some(Self {
                    fg: color,
                    bg: None,
                    range,
                }));
            }
        };
        let bg = Self::parse_bg_color(&mut lex)?;
        Ok(Some(Self { fg, bg, range }))
    }

    pub fn iter<'a>(value: &'a str) -> Iter<'a> {
        Iter {
            literal: value,
            iterator: value.char_indices(),
            open: None,
        }
    }
}

pub struct Iter<'a> {
    literal: &'a str,
    iterator: CharIndices<'a>,
    open: Option<usize>,
}

impl Iterator for Iter<'_> {
    type Item = Result<ColorSpec, &'static str>;

    fn next(&mut self) -> Option<Self::Item> {
        fn make_err(
            err: &'static str,
            range: Range<usize>,
        ) -> Option<Result<ColorSpec, &'static str>> {
            Some(Err(format!("{} at {:?}", err, range).leak()))
        }

        for (index, ch) in &mut self.iterator {
            match ch {
                '{' => self.open = Some(index),
                '}' if self.open.is_some() => {
                    let range = self.open.take().unwrap()..index + 1;
                    match ColorSpec::parse(&self.literal, range.clone()) {
                        Ok(Some(spec)) => return Some(Ok(spec)),
                        Err(err) => return make_err(err, range),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        self.open
            .and_then(|n| make_err("Curly brace is not closed", n..self.literal.len()))
    }
}
