use crate::{
    error::LoxError,
    expr::{Expr, Literal},
    token::{Token, TokenType},
};

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

macro_rules! binary_rules {
    ($($Name:ident -> $Child:ident: $($Operator:ident),+);*$(;)?) => {
        $(
            fn $Name(&mut self) -> Result<Expr, LoxError> {
                let mut expr = self.$Child()?;

                while $(self.match_token(TokenType::$Operator))||+ {
                    let operator = self.previous();
                    let right = self.$Child()?;
                    expr = Expr::Binary {
                        left: Box::new(expr),
                        operator,
                        right: Box::new(right)
                    };
                }

                Ok(expr)
            }
        )*
    };
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, current: 0 }
    }

    pub fn parse(&mut self) -> Result<Expr, LoxError> {
        self.expression()
    }

    fn synchronize(&mut self) {
        self.advance();

        while !self.is_at_end() {
            if self.previous().token_type == TokenType::Semicolon {
                return;
            }

            match self.peek().token_type {
                TokenType::Class
                | TokenType::Fun
                | TokenType::Var
                | TokenType::For
                | TokenType::If
                | TokenType::While
                | TokenType::Print
                | TokenType::Return => return,
                _ => {
                    self.advance();
                }
            }
        }
    }

    fn expression(&mut self) -> Result<Expr, LoxError> {
        self.equality()
    }

    binary_rules! {
        equality -> comparison: BangEqual, EqualEqual;
        comparison -> term: Greater, GreaterEqual, Less, LessEqual;
        term -> factor: Minus, Plus;
        factor -> unary: Slash, Star;
    }

    fn unary(&mut self) -> Result<Expr, LoxError> {
        if self.match_token(TokenType::Bang) || self.match_token(TokenType::Minus) {
            let operator = self.previous();
            let right = self.unary()?;
            return Ok(Expr::Unary {
                operator,
                right: Box::new(right),
            });
        }

        self.primary()
    }

    fn primary(&mut self) -> Result<Expr, LoxError> {
        if self.match_token(TokenType::False) {
            Ok(Expr::Literal(Literal::False))
        } else if self.match_token(TokenType::True) {
            Ok(Expr::Literal(Literal::True))
        } else if self.match_token(TokenType::Nil) {
            Ok(Expr::Literal(Literal::Nil))
        } else if let TokenType::Number(value) = self.peek().token_type {
            self.advance();
            Ok(Expr::Literal(Literal::Number(value)))
        } else if let TokenType::String(value) = self.peek().token_type {
            self.advance();
            Ok(Expr::Literal(Literal::String(value)))
        } else if self.match_token(TokenType::LeftParen) {
            let expr = self.expression()?;
            self.consume(TokenType::RightParen, "Expected ')' after expression.")?;
            Ok(Expr::Grouping {
                expr: Box::new(expr),
            })
        } else {
            Err(LoxError::syntax(self.peek(), "Expected expression."))
        }
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<(), LoxError> {
        if self.check(token_type) {
            self.advance();
            Ok(())
        } else {
            Err(LoxError::syntax(self.peek(), message))
        }
    }

    fn match_token(&mut self, token_type: TokenType) -> bool {
        if self.check(token_type) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.current += 1
        }
        self.previous().clone()
    }

    fn previous(&self) -> Token {
        self.tokens[self.current - 1].clone()
    }

    fn check(&self, token_type: TokenType) -> bool {
        !self.is_at_end() && self.peek().token_type == token_type
    }

    fn peek(&self) -> Token {
        self.tokens[self.current].clone()
    }

    fn is_at_end(&self) -> bool {
        self.peek().token_type == TokenType::Eof
    }
}
