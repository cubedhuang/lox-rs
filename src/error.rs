use std::fmt::Display;

use crate::token::Token;

#[derive(Debug)]
pub struct LoxError {
    pub line: usize,
    pub col: usize,
    pub message: String,
}

impl LoxError {
    pub fn syntax(token: Token, message: &str) -> Self {
        Self {
            line: token.line,
            col: token.col,
            message: message.into(),
        }
    }
}

impl Display for LoxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}:{}] Error: {}", self.line, self.col, self.message)
    }
}
