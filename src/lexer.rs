use std::{iter::Peekable, str::CharIndices};

#[derive(Debug, PartialEq)]
pub enum TokenClass {
    Eos,
    QuotedString,
    DoubleQuotedString,
    Descriptor,
    Integer,
    Float,
    Connector,
    AngleString,
    Keyword,
}

#[derive(Debug)]
pub struct Token {
    pub class: TokenClass,
}

pub struct Lexer<'src> {
    source: &'src str,
    chars: Peekable<CharIndices<'src>>,
    current: usize,
}

impl<'src> Lexer<'src> {
    pub fn new(source: &'src str) -> Self {
        Lexer {
            source,
            chars: source.char_indices().peekable(),
            current: 0,
        }
    }

    pub fn next_token(&mut self) -> Token {
        if let Some(c) = self.advance() {
            match c {
                '"' => self.lex_double_quoted_string(),
                _ => panic!("Can't lex that!"),
            }
        } else {
            Token { class: TokenClass::Eos }
        }
    }

    fn lex_double_quoted_string(&mut self) -> Token {
        Token { class: TokenClass::DoubleQuotedString }
    }

    fn advance(&mut self) -> Option<char> {
        if let Some((idx, c)) = self.chars.next() {
            self.current = idx + c.len_utf8();
            Some(c)
        } else {
            self.current = self.source.len();
            None
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.chars.peek().map(|&(_, c)| c)
    }
}