use crate::{
    Result,
    fmt::parser::{
        ParseResult,
        util::{RawFormatBuilder, color_tag, style_code, style_tag, true_color},
    },
};
use colored::Color;
use logos::{Lexer, Logos};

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
    #[regex("[1-9]")]
    Single,
    #[token(".")]
    Period,
}

pub struct Parser<'a> {
    info: RawFormatBuilder,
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
            self.info.fg(Some(color));
        } else {
            self.info.bg(Some(color));
        }
        self.should_continue()
    }

    fn with_color_unset(&mut self, fg: bool) {
        if fg {
            self.info.fg(None);
        } else {
            self.info.bg(None);
        }
    }

    fn color(&mut self, fg: bool) -> Result<bool> {
        match self.lex.next().unwrap() {
            Ok(Token::Hex) => self.with_color_set(fg, true_color(self.lex.slice())),
            Ok(Token::BrightWord) => self.with_color_set(
                fg,
                color_tag(&self.lex.slice().replacen('!', "bright ", 1))?,
            ),
            Ok(Token::Word) => self.with_color_set(fg, color_tag(self.lex.slice())?),
            Ok(Token::Period) => {
                self.with_color_unset(fg);
                Ok(true)
            }
            Ok(Token::End) => {
                self.with_color_unset(fg);
                Ok(false)
            }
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
                self.info.style(Some(style_tag(self.lex.slice())?));
                self.must_end()
            }
            Ok(Token::Single) => {
                self.info.style(Some(style_code(self.lex.slice())?));
                self.must_end()
            }
            Ok(Token::End) => {
                self.info.style(None);
                self.info.end()
            }
            _ => Err("Cannot parse style")?,
        }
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
            Ok(Token::End) => self.info.end(),
            _ => Err("Expected '}'")?,
        }
    }
}

pub fn parse(source: &str) -> ParseResult {
    let mut this = Parser::new(source);
    if !this.begin() {
        return Ok(None);
    }
    if !this.color(true)? {
        return this.info.end();
    }
    if !this.color(false)? {
        return this.info.end();
    }
    this.style()
}
