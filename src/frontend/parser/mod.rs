pub mod ast;

use crate::frontend::lexer::{Lexer, token::Token, token::TokenKind};
use crate::frontend::parser::ast::{ExprKind, ExprNode, Node, StmtKind, StmtNode};
use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;
use utils::Location;

#[derive(Error, Debug, Diagnostic)]
pub enum ParseError {
    #[error("unexpected token")]
    #[diagnostic(
        code(parser::unexpected_token),
        help("this token cannot appear in this position")
    )]
    UnexpectedToken {
        #[source_code]
        src: NamedSource<String>,
        #[label("unexpected token here")]
        span: SourceSpan,
    },

    #[error("unexpected end of file")]
    #[diagnostic(
        code(parser::unexpected_eof),
        help("the parser expected more input to finish this statement")
    )]
    UnexpectedEof {
        #[source_code]
        src: NamedSource<String>,
        #[label("input ends here")]
        span: SourceSpan,
    },

    #[error("invalid integer literal")]
    #[diagnostic(
        code(parser::invalid_int),
        help("use an integer literal that fits in a 64-bit signed integer")
    )]
    InvalidInt {
        #[source_code]
        src: NamedSource<String>,
        #[label("this integer literal cannot be parsed as an `i64`")]
        span: SourceSpan,
    },

    #[error("invalid float literal")]
    #[diagnostic(
        code(parser::invalid_float),
        help("use a floating-point literal that can be represented as an `f64`")
    )]
    InvalidFloat {
        #[source_code]
        src: NamedSource<String>,
        #[label("this float literal cannot be parsed as an `f64`")]
        span: SourceSpan,
    },
}

struct Parser<'a> {
    lexer: Lexer<'a>,
}

impl<'a> Parser<'a> {
    fn new(lexer: Lexer<'a>) -> Self {
        Self { lexer }
    }

    fn token_span(&self, token: &Token) -> SourceSpan {
        let src = &self.lexer.source()[token.offset..];
        let len = match &token.kind {
            TokenKind::String(s) => s.len() + 2,
            TokenKind::Int(s) | TokenKind::Float(s) | TokenKind::Ident(s) => s.len(),
            TokenKind::Illegal(c) => c.len_utf8(),
            TokenKind::Eof => 0,
            _ => src
                .char_indices()
                .take_while(|(_, c)| c.is_alphanumeric() || *c == '_')
                .last()
                .map(|(i, c)| i + c.len_utf8())
                .unwrap_or_else(|| src.chars().next().map_or(1, char::len_utf8)),
        };
        (token.offset, len).into()
    }

    fn unexpected_eof(&self) -> ParseError {
        ParseError::UnexpectedEof {
            src: self.lexer.named_source(),
            span: (self.lexer.source().len(), 0).into(),
        }
    }

    fn unexpected_token(&self, token: &Token) -> ParseError {
        ParseError::UnexpectedToken {
            src: self.lexer.named_source(),
            span: self.token_span(token),
        }
    }

    //TODO: use pratt parsing for binary expressions
    fn parse_expr(&mut self) -> Result<ExprNode, ParseError> {
        let token = match self.lexer.next() {
            Some(token) => token,
            None => return Err(self.unexpected_eof()),
        };
        let span = self.token_span(&token);
        match token.kind {
            TokenKind::Int(s) => {
                let value = s.parse::<i64>().map_err(|_| ParseError::InvalidInt {
                    src: self.lexer.named_source(),
                    span,
                })?;
                Ok(Node::new(ExprKind::IntLit(value), token.pos))
            }
            TokenKind::Float(s) => {
                let value = s.parse::<f64>().map_err(|_| ParseError::InvalidFloat {
                    src: self.lexer.named_source(),
                    span,
                })?;
                Ok(Node::new(ExprKind::FloatLit(value), token.pos))
            }
            _ => Err(ParseError::UnexpectedToken {
                src: self.lexer.named_source(),
                span,
            }),
        }
    }

    fn parse_return_stmt(
        &mut self,
        return_token: Token,
        stmts: &mut Vec<StmtNode>,
    ) -> Result<(), ParseError> {
        debug_assert!(return_token.kind == TokenKind::Return);
        let expr = self.parse_expr()?;
        self.expect(TokenKind::SemiColon)?;
        stmts.push(Node::new(StmtKind::Return(expr), return_token.pos));
        Ok(())
    }

    fn expect(&mut self, kind: TokenKind) -> Result<(), ParseError> {
        let token = match self.lexer.next() {
            Some(token) => token,
            None => return Err(self.unexpected_eof()),
        };
        if token.kind != kind {
            return Err(self.unexpected_token(&token));
        }
        Ok(())
    }

    fn parse_stmts(&mut self, stmts: &mut Vec<StmtNode>) -> Result<(), ParseError> {
        while let Some(token) = self.lexer.next() {
            if token.kind == TokenKind::Return {
                self.parse_return_stmt(token, stmts)?;
            } else {
                return Err(self.unexpected_token(&token));
            }
        }
        Ok(())
    }

    fn parse(&mut self) -> Vec<StmtNode> {
        let mut stmts = Vec::new();
        //TODO: handle these errors better
        self.parse_stmts(&mut stmts).unwrap();
        stmts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::parser::ast::ExprKind::*;
    use crate::frontend::parser::ast::StmtKind::*;
    fn ast<K>(kind: K, pos: Location) -> Node<K> {
        Node { kind, pos }
    }

    #[test]
    fn parse_return_stmt() {
        let test_str = "return 69;";
        let mut parser = Parser::new(Lexer::new("test", test_str));
        let nodes = parser.parse();
        assert_eq!(
            ast(
                Return(ast(IntLit(69), Location { row: 1, col: 8 })),
                Location { row: 1, col: 1 }
            ),
            nodes[0]
        );
    }

    #[test]
    fn parse_return_float_stmt() {
        let test_str = "return 3.14;";
        let mut parser = Parser::new(Lexer::new("test", test_str));
        let nodes = parser.parse();
        assert_eq!(
            ast(
                Return(ast(FloatLit(3.14), Location { row: 1, col: 8 })),
                Location { row: 1, col: 1 }
            ),
            nodes[0]
        );
    }
}
