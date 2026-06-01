use std::{iter::Peekable, str::CharIndices};

#[derive(Debug, PartialEq)]
pub enum TokenClass<'src> {
    // Connectors
    LParen,
    RParen,
    Equal,
    Colon,
    Semicolon,
    LSqr,
    RSqr,
    LCurly,
    RCurly,
    Pipe,
    Star,
    Plus,
    Minus,
    At,
    Comma,
    Dot,
    Question,
    Dollar,
    Slash,

    // These aren't treated as connectors in original Thrax compile,
    // they are used to lex ANGLE_STRING, but I'm confused by this
    // because IIRC <> is only used to surround floating point weights
    LAngle,
    RAngle,

    // Literals
    QuotedString(&'src str),
    DoubleQuotedString(&'src str),
    Integer(i64),
    Float(f64),

    // Identifier
    Descriptor(&'src str),

    // Keywords
    Import,
    As,
    Export,
    Func,
    Return,
    Byte,
    Utf8,

    // End of source
    Eos,
}

#[derive(Debug, PartialEq)]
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
                '(' => Token { class: TokenClass::LParen },
                ')' => Token { class: TokenClass::RParen },
                '=' => Token { class: TokenClass::Equal },
                ':' => Token { class: TokenClass::Colon },
                ';' => Token { class: TokenClass::Semicolon },
                '[' => Token { class: TokenClass::LSqr },
                ']' => Token { class: TokenClass::RSqr },
                '{' => Token { class: TokenClass::LCurly },
                '}' => Token { class: TokenClass::RCurly },
                '|' => Token { class: TokenClass::Pipe },
                '*' => Token { class: TokenClass::Star },
                '+' => Token { class: TokenClass::Plus },
                '-' => Token { class: TokenClass::Minus },
                '@' => Token { class: TokenClass::At },
                ',' => Token { class: TokenClass::Comma },
                '.' => Token { class: TokenClass::Dot },
                '?' => Token { class: TokenClass::Question },
                '$' => Token { class: TokenClass::Dollar },
                '/' => Token { class: TokenClass::Slash },
                '<' => Token { class: TokenClass::LAngle },
                '>' => Token { class: TokenClass::RAngle },
                '\'' => self.lex_string_literal(c),
                '"' => self.lex_string_literal(c),
                '0'..='9' => self.lex_number_literal(),
                'a'..='z' | 'A'..='Z' | '_' => self.lex_descriptor_or_keyword(),
                '#' => { self.lex_comment(); self.next_token() },
                _ => panic!("Can't lex character {}", c),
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
        while self.peek_is_alphanumeric() {
            self.advance();
        }

        let lexeme = self.current_lexeme();

        let class = self.lookup_keyword(&lexeme)
            .unwrap_or(TokenClass::Descriptor(lexeme));

        Token { class }
    }

    fn lex_comment(&mut self) {
        while self.peek() != Some('\n') && !self.is_done {
            self.advance();
        }
    }

    fn current_lexeme(&self) -> &'src str {
        &self.source[self.start..self.current]
    }

    fn peek_is_digit(&mut self) -> bool {
        self.peek().map_or(false, |c| c.is_ascii_digit())
    }

    fn peek_is_alphanumeric(&mut self) -> bool {
        self.peek().map_or(false, |c| c.is_ascii_alphanumeric() || c == '_')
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
            "func"   => Some(TokenClass::Func),
            "return" => Some(TokenClass::Return),
            "byte"   => Some(TokenClass::Byte),
            "utf8"   => Some(TokenClass::Utf8),
            _        => None,
        }
    }
}