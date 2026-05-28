use std::{iter::Peekable, str::CharIndices};

#[derive(Debug, PartialEq)]
pub enum TokenClass<'src> {
    Eos,
    QuotedString,
    DoubleQuotedString(&'src str),
    Descriptor,
    Integer,
    Float,
    Connector,
    AngleString,
    Keyword,
}

#[derive(Debug)]
pub struct Token<'src> {
    pub class: TokenClass<'src>,
}

pub struct Lexer<'src> {
    source: &'src str,
    chars: Peekable<CharIndices<'src>>,
    start: usize,
    current: usize,
    is_done: bool,
}

impl<'src> Iterator for Lexer<'src> {
    type Item = Token<'src>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_done { return None; }

        let token = self.next_token();

        if token.class == TokenClass::Eos {
            self.is_done = true;
        }

        Some(token)
    }
}

impl<'src> Lexer<'src> {
    pub fn new(source: &'src str) -> Self {
        Lexer {
            source,
            chars: source.char_indices().peekable(),
            start: 0,
            current: 0,
            is_done: false,
        }
    }

    fn next_token(&mut self) -> Token<'src> {
        self.start = self.current;

        if let Some(c) = self.advance() {
            match c {
                '"' => self.lex_double_quoted_string(),
                _ => panic!("Can't lex that!"),
            }
        } else {
            Token { class: TokenClass::Eos }
        }
    }

    fn lex_double_quoted_string(&mut self) -> Token<'src> {
        while self.peek() != Some('"') { // consume string contents
            self.advance();
        }
        self.advance(); // consume closing "

        let literal = &self.source[self.start+1..self.current-1]; // exclude quotes
        Token { class: TokenClass::DoubleQuotedString(literal) }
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