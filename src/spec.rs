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

enum FgFlow {
    Color { color: Color, end: bool },
    None { end: bool },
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

    fn parse_fg_color(lex: &mut Lexer<Token>) -> Result<FgFlow, &'static str> {
        match lex.next() {
            Some(Ok(Token::ColorHex)) => {
                let r = u8::from_str_radix(&lex.slice()[0..2], 16).unwrap();
                let g = u8::from_str_radix(&lex.slice()[2..4], 16).unwrap();
                let b = u8::from_str_radix(&lex.slice()[4..], 16).unwrap();
                let end = Self::assert_period_or_end(lex)?;
                Ok(FgFlow::Color {
                    color: Color::TrueColor { r, g, b },
                    end,
                })
            }
            Some(Ok(Token::ColorTag)) => {
                let tag = lex.slice().replacen('!', "bright ", 1);
                let end = Self::assert_period_or_end(lex)?;
                Ok(FgFlow::Color {
                    color: tag.parse::<Color>().or(Err("Invalid color tag"))?,
                    end,
                })
            }
            Some(Ok(Token::Period)) => Ok(FgFlow::None { end: false }),
            Some(Ok(Token::End)) => Ok(FgFlow::None { end: true }),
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
            FgFlow::Color { color, end: false } => Some(color),
            FgFlow::Color { color, .. } => {
                return Ok(Some(Self {
                    fg: Some(color),
                    bg: None,
                    range,
                }));
            }
            FgFlow::None { end: false } => None,
            FgFlow::None { .. } => {
                return Ok(Some(Self {
                    fg: None,
                    bg: None,
                    range,
                }));
            }
        };
        let bg = Self::parse_bg_color(&mut lex)?;
        Ok(Some(Self { fg, bg, range }))
    }
}
