use crate::{Result, fmt::RawFormat};
use colored::Color;
use logos::{Lexer, Logos};
use std::str::FromStr;

type ParseResult = Result<Option<RawFormat>>;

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
}

struct Parser<'a> {
    info: RawFormat,
    lex: Lexer<'a, Token>,
}

impl<'a> Parser<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            info: Default::default(),
            lex: Token::lexer(source),
        }
    }

    fn begin(&mut self) -> bool {
        matches!(self.lex.next(), Some(Ok(Token::Begin)))
    }

    fn with_color_set(&mut self, fg: bool, color: Color) -> Result<bool> {
        if fg {
            self.info.fg = Some(color);
        } else {
            self.info.bg = Some(color);
        }
        self.should_continue()
    }

    fn color(&mut self, fg: bool) -> Result<bool> {
        match self.lex.next().unwrap() {
            Ok(Token::Hex) => self.with_color_set(fg, true_color(self.lex.slice())),
            Ok(Token::BrightWord) => self.with_color_set(fg, bright_color(self.lex.slice())?),
            Ok(Token::Word) => self.with_color_set(fg, regular_color(self.lex.slice())?),
            Ok(Token::Period) => Ok(true),
            Ok(Token::End) => Ok(false),
            _ => Err(if fg {
                "Cannot parse foreground color"
            } else {
                "Cannot parse background color"
            })?,
        }
    }

    fn style(mut self) -> ParseResult {
        match self.lex.next().unwrap() {
            Ok(Token::Word) => {
                self.info.style = Some(style(self.lex.slice())?);
                self.must_end()
            }
            Ok(Token::End) => self.consume(true),
            _ => Err("Cannot parse style")?,
        }
    }

    fn consume(self, shorthand: bool) -> ParseResult {
        if shorthand && self.info.is_empty() {
            Err("Consider using shorthand {c.}")?;
        }
        Ok(Some(self.info))
    }

    fn should_continue(&mut self) -> Result<bool> {
        Ok(match self.lex.next().unwrap() {
            Ok(Token::Period) => true,
            Ok(Token::End) => false,
            _ => Err("Expected '.' or '}'")?,
        })
    }

    fn must_end(mut self) -> ParseResult {
        match self.lex.next().unwrap() {
            Ok(Token::End) => self.consume(true),
            _ => Err("Expected '}'")?,
        }
    }
}

fn true_color(hex: &str) -> Color {
    Color::TrueColor {
        r: u8::from_str_radix(&hex[0..2], 16).unwrap(),
        g: u8::from_str_radix(&hex[2..4], 16).unwrap(),
        b: u8::from_str_radix(&hex[4..6], 16).unwrap(),
    }
}

fn regular_color(tag: &str) -> Result<Color> {
    Color::from_str(tag).map_err(|_| "Invalid color tag".into())
}

fn bright_color(tag: &str) -> Result<Color> {
    Color::from_str(&tag.replacen('!', "bright ", 1)).map_err(|_| "Invalid color tag".into())
}

fn style(tag: &str) -> Result<char> {
    Ok(match tag {
        "bold" => '1',
        "dimmed" => '2',
        "underline" => '4',
        "reversed" => '7',
        "italic" => '3',
        "blink" => '5',
        "hidden" => '8',
        "strikethrough" => '9',
        _ => Err("Invalid style")?,
    })
}

pub fn parse(source: &str) -> ParseResult {
    let mut this = Parser::new(source);
    if !this.begin() {
        return Ok(None);
    }
    if !this.color(true)? {
        return this.consume(false);
    }
    if !this.color(false)? {
        return this.consume(true);
    }
    this.style()
}
