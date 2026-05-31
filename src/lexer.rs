use std::{iter::Peekable, str::CharIndices};

#[derive(Debug, PartialEq)]
pub enum TokenClass<'src> {
    Eos,
    QuotedString(&'src str),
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

impl<'src> Lexer<'src> {
    pub fn new() -> Self {
        Lexer {
            source: "",
            chars: "".char_indices().peekable(),
            start: 0,
            current: 0,
            is_done: false,
        }
    }

    pub fn lex(&mut self, source: &'src str) -> Vec<Token<'src>> {
        self.source = source;
        self.chars = source.char_indices().peekable();

        let mut tokens = Vec::new();

        while !self.is_done {
            let token = self.next_token();

            if token.class == TokenClass::Eos {
                self.is_done = true;
            }

            tokens.push(token);
        }

        tokens
    }

    fn next_token(&mut self) -> Token<'src> {
        self.start = self.current;

        if let Some(c) = self.advance() {
            match c {
                '\'' => self.lex_string(c),
                '"' => self.lex_string(c),
                _ => panic!("Can't lex that!"),
            }
        } else {
            Token { class: TokenClass::Eos }
        }
    }

    fn lex_string(&mut self, quote: char) -> Token<'src> {
        while self.peek() != Some(quote) { // consume string contents
            self.advance();
        }
        self.advance(); // consume closing quote

        let literal = &self.source[self.start+1..self.current-1]; // exclude quotes
        
        if quote == '"' {
            Token { class: TokenClass::DoubleQuotedString(literal) }
        } else {
            Token { class: TokenClass::QuotedString(literal) }
        }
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