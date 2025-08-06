use std::ops::Range;

use colored::Color;
use logos::{Lexer, Logos};

#[derive(Logos)]
enum Token {
    #[token("{c.")]
    Begin,
    #[token("}")]
    End,
    #[regex("[a-f0-9]{6}"i)]
    ColorHex,
    #[regex("!?[a-z]+")]
    ColorTag,
    #[token(".")]
    Period,
}

pub struct ColorSpec {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub range: Range<usize>,
}

struct ParseFgColor {
    color: Option<Color>,
    end: bool,
}

impl ColorSpec {
    fn assert_period_or_end(lex: &mut Lexer<Token>) -> Result<bool, &'static str> {
        match lex.next() {
            Some(Ok(Token::Period)) => Ok(false),
            Some(Ok(Token::End)) => Ok(true),
            _ => Err("Expected period"),
        }
    }

    fn assert_end(lex: &mut Lexer<Token>) -> Result<(), &'static str> {
        match lex.next() {
            Some(Ok(Token::End)) => Ok(()),
            _ => Err("Cannot parse end of spec"),
        }
    }

    fn parse_hex(lex: &mut Lexer<Token>, start: usize) -> Result<u8, &'static str> {
        let slice = &lex.slice()[start..start + 2];
        u8::from_str_radix(slice, 16)
            .or_else(|_| Err(format!("Cannot parse '{slice}' into u8").leak() as &_))
    }

    fn parse_fg_color(lex: &mut Lexer<Token>) -> Result<ParseFgColor, &'static str> {
        match lex.next() {
            Some(Ok(Token::ColorHex)) => Ok(ParseFgColor {
                color: Some(Color::TrueColor {
                    r: Self::parse_hex(lex, 0)?,
                    g: Self::parse_hex(lex, 2)?,
                    b: Self::parse_hex(lex, 4)?,
                }),
                end: Self::assert_period_or_end(lex)?,
            }),
            Some(Ok(Token::ColorTag)) => Ok(ParseFgColor {
                color: Some(
                    lex.slice()
                        .replacen('!', "bright ", 1)
                        .parse::<Color>()
                        .or(Err("Invalid color tag"))?,
                ),
                end: Self::assert_period_or_end(lex)?,
            }),
            Some(Ok(Token::Period)) => Ok(ParseFgColor {
                color: None,
                end: false,
            }),
            Some(Ok(Token::End)) => Ok(ParseFgColor {
                color: None,
                end: true,
            }),
            _ => Err("Cannot parse foreground color"),
        }
    }

    fn parse_bg_color(lex: &mut Lexer<Token>) -> Result<Option<Color>, &'static str> {
        match lex.next() {
            Some(Ok(Token::ColorHex)) => {
                let r = u8::from_str_radix(&lex.slice()[0..2], 16).unwrap();
                let g = u8::from_str_radix(&lex.slice()[2..4], 16).unwrap();
                let b = u8::from_str_radix(&lex.slice()[4..], 16).unwrap();
                Self::assert_end(lex)?;
                Ok(Some(Color::TrueColor { r, g, b }))
            }
            Some(Ok(Token::ColorTag)) => {
                let tag = lex.slice().replacen('!', "bright ", 1);
                Self::assert_end(lex)?;
                Ok(Some(tag.parse::<Color>().or(Err("Invalid color tag"))?))
            }
            Some(Ok(Token::End)) => Ok(None),
            _ => Err("Cannot parse background color"),
        }
    }

    pub fn parse(value: &str, range: Range<usize>) -> Result<Option<Self>, &'static str> {
        let mut lex = Token::lexer(&value[range.clone()]);
        if !matches!(lex.next(), Some(Ok(Token::Begin))) {
            return Ok(None);
        }
        let fg = match Self::parse_fg_color(&mut lex)? {
            ParseFgColor { color, end: false } => color,
            ParseFgColor { color, .. } => {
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
}
