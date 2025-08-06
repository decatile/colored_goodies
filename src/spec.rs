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
    #[regex("![a-z]+")]
    BrightWord,
    #[regex("[a-z]+")]
    Word,
    #[token(".")]
    Period,
    #[token(",")]
    Comma,
}

pub struct Spec {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub style: Option<char>,
    pub range: Range<usize>,
}

struct ColorTerm {
    color: Option<Color>,
    end: bool,
}

impl Spec {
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

    fn parse_hex(lex: &mut Lexer<Token>, start: usize) -> SResult<u8> {
        let slice = &lex.slice()[start..start + 2];
        u8::from_str_radix(slice, 16)
            .or_else(|_| Err(format!("Cannot parse '{slice}' into u8").leak() as &_))
    }

    fn parse_bright_color(lex: &mut Lexer<Token>) -> SResult<Color> {
        format!("bright {}", &lex.slice()[1..])
            .parse()
            .or(Err("Invalid color tag"))
    }

    fn parse_normal_color(lex: &mut Lexer<Token>) -> SResult<Color> {
        lex.slice().parse().or(Err("Invalid color tag"))
    }

    fn parse_color(lex: &mut Lexer<Token>, hint: &'static str) -> SResult<ColorTerm> {
        Ok(match lex.next() {
            Some(Ok(Token::Hex)) => ColorTerm {
                color: Some(Color::TrueColor {
                    r: Self::parse_hex(lex, 0)?,
                    g: Self::parse_hex(lex, 2)?,
                    b: Self::parse_hex(lex, 4)?,
                }),
                end: Self::assert_period_or_end(lex)?,
            },
            Some(Ok(Token::BrightWord)) => ColorTerm {
                color: Some(Self::parse_bright_color(lex)?),
                end: Self::assert_period_or_end(lex)?,
            },
            Some(Ok(Token::Word)) => ColorTerm {
                color: Some(Self::parse_normal_color(lex)?),
                end: Self::assert_period_or_end(lex)?,
            },
            Some(Ok(Token::Period)) => ColorTerm {
                color: None,
                end: false,
            },
            Some(Ok(Token::End)) => ColorTerm {
                color: None,
                end: true,
            },
            _ => Err(hint)?,
        })
    }

    fn parse_style(lex: &mut Lexer<Token>) -> SResult<Option<char>> {
        Ok(match lex.next() {
            Some(Ok(Token::Word)) => {
                let style = match lex.slice() {
                    "bold" => '1',
                    "dimmed" => '2',
                    "underline" => '4',
                    "reversed" => '7',
                    "italic" => '3',
                    "blink" => '5',
                    "hidden" => '8',
                    "strikethrough" => '9',
                    _ => Err("Invalid style")?,
                };
                Self::assert_end(lex)?;
                Some(style)
            }
            Some(Ok(Token::End)) => None,
            _ => Err("Cannot parse style")?,
        })
    }

    fn make(
        fg: Option<Color>,
        bg: Option<Color>,
        style: Option<char>,
        range: Range<usize>,
    ) -> SResult<Option<Self>> {
        if matches!((fg, bg, style), (None, None, None)) {
            Err("Consider using {c.} as shorthand to reset everything")
        } else {
            Ok(Some(Self {
                fg,
                bg,
                style,
                range,
            }))
        }
    }

    pub fn parse(value: &str, range: Range<usize>) -> SResult<Option<Self>> {
        let mut lex = Token::lexer(&value[range.clone()]);
        if !matches!(lex.next(), Some(Ok(Token::Begin))) {
            return Ok(None);
        }
        let fg = match Self::parse_color(&mut lex, "Cannot parse foreground color")? {
            ColorTerm { color, end: false } => color,
            ColorTerm { color, .. } => {
                return Ok(Some(Self {
                    fg: color,
                    bg: None,
                    style: None,
                    range,
                }));
            }
        };
        let bg = match Self::parse_color(&mut lex, "Cannot parse background color")? {
            ColorTerm { color, end: false } => color,
            ColorTerm { color, .. } => return Self::make(fg, color, None, range),
        };
        let style = Self::parse_style(&mut lex)?;
        Self::make(fg, bg, style, range)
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
    type Item = Result<Spec, &'static str>;

    fn next(&mut self) -> Option<Self::Item> {
        fn make_err(err: &'static str, range: Range<usize>) -> Option<Result<Spec, &'static str>> {
            Some(Err(format!("{} at {:?}", err, range).leak()))
        }

        for (index, ch) in &mut self.iterator {
            match ch {
                '{' => self.open = Some(index),
                '}' if self.open.is_some() => {
                    let range = self.open.take().unwrap()..index + 1;
                    match Spec::parse(&self.literal, range.clone()) {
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
