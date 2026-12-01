pub mod ast;

use crate::frontend::lexer::{Lexer, token::Token, token::TokenKind};
use crate::frontend::parser::ast::{
    BinaryOp, ExprKind, ExprNode, Node, StmtKind, StmtNode, UnaryOp,
};
use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;
use utils::Location;

const PREFIX_BINDING_POWER: u8 = 9;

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
    peeked: Option<Token>,
}

impl<'a> Parser<'a> {
    fn new(lexer: Lexer<'a>) -> Self {
        Self {
            lexer,
            peeked: None,
        }
    }

    fn peek_kind(&mut self) -> Option<TokenKind> {
        if self.peeked.is_none() {
            self.peeked = self.lexer.next();
        }
        self.peeked.as_ref().map(|token| token.kind.clone())
    }

    fn next_token(&mut self) -> Option<Token> {
        self.peeked.take().or_else(|| self.lexer.next())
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

    fn parse_expr(&mut self) -> Result<ExprNode, ParseError> {
        self.parse_expr_bp(0)
    }

    fn parse_expr_bp(&mut self, min_bp: u8) -> Result<ExprNode, ParseError> {
        let mut lhs = self.parse_prefix()?;

        while let Some(kind) = self.peek_kind() {
            let Some((op, lbp, rbp)) = infix_binding_power(&kind) else {
                break;
            };
            if lbp < min_bp {
                break;
            }

            let _ = self.next_token().expect("operator token was peeked");
            let rhs = self.parse_expr_bp(rbp)?;
            let pos = lhs.pos;
            lhs = Node::new(
                ExprKind::Binary {
                    op,
                    left: Box::new(lhs),
                    right: Box::new(rhs),
                },
                pos,
            );
        }

        Ok(lhs)
    }

    fn parse_prefix(&mut self) -> Result<ExprNode, ParseError> {
        let token = match self.next_token() {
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
            TokenKind::Minus => {
                let expr = self.parse_expr_bp(PREFIX_BINDING_POWER)?;
                Ok(Node::new(
                    ExprKind::Unary {
                        op: UnaryOp::Neg,
                        expr: Box::new(expr),
                    },
                    token.pos,
                ))
            }
            TokenKind::Bang => {
                let expr = self.parse_expr_bp(PREFIX_BINDING_POWER)?;
                Ok(Node::new(
                    ExprKind::Unary {
                        op: UnaryOp::Not,
                        expr: Box::new(expr),
                    },
                    token.pos,
                ))
            }
            TokenKind::LParen => {
                let expr = self.parse_expr_bp(0)?;
                self.expect(TokenKind::RParen)?;
                Ok(expr)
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
        let token = match self.next_token() {
            Some(token) => token,
            None => return Err(self.unexpected_eof()),
        };
        if token.kind != kind {
            return Err(self.unexpected_token(&token));
        }
        Ok(())
    }

    fn parse_stmts(&mut self, stmts: &mut Vec<StmtNode>) -> Result<(), ParseError> {
        while let Some(token) = self.next_token() {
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

/// Returns the operator and its left/right binding powers.
///
/// Higher binding powers bind tighter. The right binding power is one greater
/// than the left so operators at the same precedence parse left-associatively.
fn infix_binding_power(kind: &TokenKind) -> Option<(BinaryOp, u8, u8)> {
    let (op, lbp, rbp) = match kind {
        TokenKind::EqualEqual => (BinaryOp::Eq, 1, 2),
        TokenKind::BangEqual => (BinaryOp::Ne, 1, 2),
        TokenKind::Less => (BinaryOp::Lt, 3, 4),
        TokenKind::LessEqual => (BinaryOp::Le, 3, 4),
        TokenKind::Greater => (BinaryOp::Gt, 3, 4),
        TokenKind::GreaterEqual => (BinaryOp::Ge, 3, 4),
        TokenKind::Plus => (BinaryOp::Add, 5, 6),
        TokenKind::Minus => (BinaryOp::Sub, 5, 6),
        TokenKind::Star => (BinaryOp::Mul, 7, 8),
        TokenKind::Slash => (BinaryOp::Div, 7, 8),
        _ => return None,
    };
    Some((op, lbp, rbp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::parser::ast::ExprKind::*;
    use crate::frontend::parser::ast::StmtKind::*;
    use crate::frontend::parser::ast::{BinaryOp, UnaryOp};

    fn ast<K>(kind: K, pos: Location) -> Node<K> {
        Node { kind, pos }
    }

    fn loc(row: u32, col: u32) -> Location {
        Location { row, col }
    }

    fn binary(op: BinaryOp, left: ExprNode, right: ExprNode, pos: Location) -> ExprNode {
        ast(
            Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
            pos,
        )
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
        let test_str = "return 2.5;";
        let mut parser = Parser::new(Lexer::new("test", test_str));
        let nodes = parser.parse();
        assert_eq!(
            ast(
                Return(ast(FloatLit(2.5), Location { row: 1, col: 8 })),
                Location { row: 1, col: 1 }
            ),
            nodes[0]
        );
    }

    #[test]
    fn parse_binary_precedence() {
        let test_str = "return 1 + 2 * 3;";
        let mut parser = Parser::new(Lexer::new("test", test_str));
        let nodes = parser.parse();
        assert_eq!(
            ast(
                Return(binary(
                    BinaryOp::Add,
                    ast(IntLit(1), loc(1, 8)),
                    binary(
                        BinaryOp::Mul,
                        ast(IntLit(2), loc(1, 12)),
                        ast(IntLit(3), loc(1, 16)),
                        loc(1, 12),
                    ),
                    loc(1, 8),
                )),
                loc(1, 1),
            ),
            nodes[0]
        );
    }

    #[test]
    fn parse_binary_left_associativity() {
        let test_str = "return 1 - 2 - 3;";
        let mut parser = Parser::new(Lexer::new("test", test_str));
        let nodes = parser.parse();
        assert_eq!(
            ast(
                Return(binary(
                    BinaryOp::Sub,
                    binary(
                        BinaryOp::Sub,
                        ast(IntLit(1), loc(1, 8)),
                        ast(IntLit(2), loc(1, 12)),
                        loc(1, 8),
                    ),
                    ast(IntLit(3), loc(1, 16)),
                    loc(1, 8),
                )),
                loc(1, 1),
            ),
            nodes[0]
        );
    }

    #[test]
    fn parse_grouping_and_unary_precedence() {
        let test_str = "return -(1 + 2) * 3;";
        let mut parser = Parser::new(Lexer::new("test", test_str));
        let nodes = parser.parse();
        assert_eq!(
            ast(
                Return(binary(
                    BinaryOp::Mul,
                    ast(
                        Unary {
                            op: UnaryOp::Neg,
                            expr: Box::new(binary(
                                BinaryOp::Add,
                                ast(IntLit(1), loc(1, 10)),
                                ast(IntLit(2), loc(1, 14)),
                                loc(1, 10),
                            )),
                        },
                        loc(1, 8),
                    ),
                    ast(IntLit(3), loc(1, 19)),
                    loc(1, 8),
                )),
                loc(1, 1),
            ),
            nodes[0]
        );
    }
}
