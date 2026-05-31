use std::{collections::HashSet, iter::Peekable, str::CharIndices};

#[derive(Debug, PartialEq)]
pub enum TokenClass<'src> {
    Eos,
    QuotedString(&'src str),
    DoubleQuotedString(&'src str),
    Descriptor(&'src str),
    Integer(i64),
    Float(f64),
    Connector,
    AngleString,
    Import,
    As,
    Export,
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
                ' ' | '\t' | '\r' | '\n' => self.next_token(),
                '\'' => self.lex_string_literal(c),
                '"' => self.lex_string_literal(c),
                '0'..='9' => return self.lex_number_literal(),
                'a'..='z' | 'A'..='Z' | '_' => return self.lex_descriptor_or_keyword(),
                _ => panic!("Can't lex that!"),
            }
        } else {
            Token { class: TokenClass::Eos }
        }
    }

    fn lex_string_literal(&mut self, quote: char) -> Token<'src> {
        while self.peek() != Some(quote) { // consume string contents
            self.advance();
        }
        self.advance(); // consume closing quote

        let lexeme = self.current_lexeme();
        let literal = &lexeme[1..lexeme.len()-1]; // exclude quotes
        
        if quote == '"' {
            Token { class: TokenClass::DoubleQuotedString(literal) }
        } else {
            Token { class: TokenClass::QuotedString(literal) }
        }
    }

    fn lex_number_literal(&mut self) -> Token<'src> {
        while self.peek_is_digit() { self.advance(); }

        if self.peek() == Some('.') {
            self.advance();

            if !self.peek_is_digit() {
                panic!("require more digits after decimal point for floats");
            }

            while self.peek_is_digit() { self.advance(); }

            let lexeme = self.current_lexeme();
            return Token {
                class: TokenClass::Float(
                    lexeme.parse()
                        .expect(format!("failed to parse float from >{}<", lexeme).as_str())
                )
            };
        }
                
        let lexeme = self.current_lexeme();
        return Token {
            class: TokenClass::Integer(
                lexeme.parse()
                    .expect(format!("failed to parse int from >{}<", lexeme).as_str())
            )
        };
    }

    fn lex_descriptor_or_keyword(&mut self) -> Token<'src> {
        while self.peek().map_or(false, |c| self.is_alpha_numeric(c)) {
            self.advance();
        }

        let lexeme = self.current_lexeme();

        let class = self.lookup_keyword(&lexeme)
            .unwrap_or(TokenClass::Descriptor(lexeme));

        Token { class }
    }

    fn current_lexeme(&self) -> &'src str {
        &self.source[self.start..self.current]
    }

    fn peek_is_digit(&mut self) -> bool {
        self.peek().map_or(false, |c| self.is_digit(c))
    }

    fn is_alpha(&self, c: char) -> bool {
        match c {
            'a'..='z' | 'A'..='Z' | '_' => true,
            _ => false,
        }
    }

    fn is_digit(&self, c: char) -> bool {
        match c {
            '0'..='9' => true,
            _ => false,
        }
    }

    fn is_alpha_numeric(&self, c: char) -> bool {
        self.is_alpha(c) || self.is_digit(c)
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

    fn lookup_keyword(&self, descriptor: &'src str) -> Option<TokenClass<'src>> {
        match descriptor {
            "import" => Some(TokenClass::Import),
            "as"     => Some(TokenClass::As),
            "export" => Some(TokenClass::Export),
            _        => None,
        }
    }
}