use crate::{
    error::LoxError,
    token::{Token, TokenType},
};

pub struct Scanner {
    src: String,
    tokens: Vec<Token>,

    start: usize,
    start_col: usize,
    current: usize,
    line: usize,
    col: usize,
}

impl Scanner {
    pub fn new(src: String) -> Self {
        Self {
            src,
            tokens: vec![],

            start: 0,
            start_col: 0,
            current: 0,
            line: 1,
            col: 1,
        }
    }

    pub fn scan_tokens(&mut self) -> Result<Vec<Token>, Vec<LoxError>> {
        let mut errors = vec![];

        while !self.is_at_end() {
            self.start = self.current;
            self.start_col = self.col;
            if let Err(error) = self.scan_token() {
                errors.push(error);
            }
        }

        self.tokens.push(Token {
            token_type: TokenType::Eof,
            line: self.line,
            col: self.col,
            lexeme: "".into(),
        });

        if errors.is_empty() {
            Ok(std::mem::take(&mut self.tokens))
        } else {
            Err(errors)
        }
    }

    fn scan_token(&mut self) -> Result<(), LoxError> {
        let c = self.advance();

        match c {
            '(' => Ok(self.add_token(TokenType::LeftParen)),
            ')' => Ok(self.add_token(TokenType::RightParen)),
            '{' => Ok(self.add_token(TokenType::LeftBrace)),
            '}' => Ok(self.add_token(TokenType::RightBrace)),
            ',' => Ok(self.add_token(TokenType::Comma)),
            '.' => Ok(self.add_token(TokenType::Dot)),
            '-' => Ok(self.add_token(TokenType::Minus)),
            '+' => Ok(self.add_token(TokenType::Plus)),
            ';' => Ok(self.add_token(TokenType::Semicolon)),
            '*' => Ok(self.add_token(TokenType::Star)),

            '!' => Ok(self.match_add_token('=', TokenType::Bang, TokenType::BangEqual)),
            '=' => Ok(self.match_add_token('=', TokenType::Equal, TokenType::EqualEqual)),
            '<' => Ok(self.match_add_token('=', TokenType::Less, TokenType::LessEqual)),
            '>' => Ok(self.match_add_token('=', TokenType::Greater, TokenType::GreaterEqual)),

            '/' => {
                if self.match_char('/') {
                    while self.peek() != '\n' && !self.is_at_end() {
                        self.advance();
                    }
                } else {
                    self.add_token(TokenType::Slash);
                }
                Ok(())
            }

            ' ' | '\r' | '\t' => Ok(()),
            '\n' => {
                self.line += 1;
                self.col = 1;
                Ok(())
            }

            '"' => self.string(),
            ('0'..='9') => self.number(),
            ('a'..='z') | ('A'..='Z') => Ok(self.identifier()),

            _ => Err(LoxError {
                line: self.line,
                col: self.col,
                message: "Unexpected character".into(),
            }),
        }
    }

    fn string(&mut self) -> Result<(), LoxError> {
        while self.peek() != '"' && !self.is_at_end() {
            if self.peek() == '\n' {
                self.line += 1;
                self.col = 1;
            }
            self.advance();
        }

        if self.is_at_end() {
            return Err(LoxError {
                line: self.line,
                col: self.col,
                message: "Unterminated string".into(),
            });
        }

        self.advance();

        let value: String = self.src[self.start + 1..self.current - 1].into();
        self.add_token(TokenType::String(value));

        Ok(())
    }

    fn number(&mut self) -> Result<(), LoxError> {
        while self.peek().is_ascii_digit() {
            self.advance();
        }

        if self.peek() == '.' && self.peek_next().is_ascii_digit() {
            self.advance();

            while self.peek().is_ascii_digit() {
                self.advance();
            }
        }

        match self.src[self.start..self.current].parse() {
            Ok(value) => {
                self.add_token(TokenType::Number(value));
                Ok(())
            }
            Err(_) => Err(LoxError {
                line: self.line,
                col: self.col,
                message: "Invalid number".into(),
            }),
        }
    }

    fn identifier(&mut self) {
        while self.peek().is_ascii_alphanumeric() {
            self.advance();
        }

        let text = &self.src[self.start..self.current];
        let token_type = if let Ok(keyword) = TokenType::try_from(text) {
            keyword
        } else {
            TokenType::Identifier(text.into())
        };

        self.add_token(token_type);
    }

    fn match_add_token(&mut self, expected: char, unmatched: TokenType, matched: TokenType) {
        if self.match_char(expected) {
            self.add_token(matched);
        } else {
            self.add_token(unmatched);
        }
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.is_at_end() || self.at(self.current) != expected {
            false
        } else {
            self.advance();
            true
        }
    }

    fn add_token(&mut self, token_type: TokenType) {
        let text: String = self.src[self.start..self.current].into();
        self.tokens.push(Token {
            token_type,
            line: self.line,
            col: self.start_col,
            lexeme: text,
        });
    }

    fn advance(&mut self) -> char {
        self.current += 1;
        self.col += 1;
        self.at(self.current - 1)
    }

    fn peek_next(&self) -> char {
        if self.current + 1 >= self.src.len() {
            '\0'
        } else {
            self.at(self.current + 1)
        }
    }

    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.at(self.current)
        }
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.src.len()
    }

    fn at(&self, index: usize) -> char {
        self.src.as_bytes()[index] as char
    }
}
