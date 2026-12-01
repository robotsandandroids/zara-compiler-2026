pub mod ast;

use crate::frontend::lexer::{Lexer, token::Location, token::Token, token::TokenKind};
use crate::frontend::parser::ast::{ExprKind, ExprNode, Node, StmtKind, StmtNode};
use std::iter::Peekable;

#[derive(Debug)]
pub enum ParseError {
    UnexpectedToken { pos: Location },
    UnexpectedEof,
    InvalidInt { pos: Location },
}

struct Parser<T: Iterator<Item = Token>> {
    lexer: Peekable<T>,
}

impl<T: Iterator<Item = Token>> Parser<T> {
    fn new(lexer: T) -> Self {
        Self {
            lexer: lexer.peekable(),
        }
    }

    //TODO: use pratt parsing for binary expressions
    fn parse_expr(&mut self) -> Result<ExprNode, ParseError> {
        let token = self.lexer.next().ok_or(ParseError::UnexpectedEof)?;
        match token.kind {
            TokenKind::Number(s) => {
                let value = s
                    .parse::<i64>()
                    .map_err(|_| ParseError::InvalidInt { pos: token.pos })?;
                Ok(Node::new(ExprKind::IntLit(value), token.pos))
            }
            _ => Err(ParseError::UnexpectedToken { pos: token.pos }),
        }
    }

    fn parse_return_stmt(&mut self, stmts: &mut Vec<StmtNode>) -> Result<(), ParseError> {
        let return_token = self.lexer.next().unwrap();
        assert!(TokenKind::Return == return_token.kind);
        let expr = self.parse_expr()?;
        self.expect(TokenKind::SemiColon)?;
        stmts.push(Node::new(StmtKind::Return(expr), return_token.pos));
        Ok(())
    }

    fn expect(&mut self, kind: TokenKind) -> Result<(), ParseError> {
        let token = self.lexer.peek().ok_or(ParseError::UnexpectedEof)?;
        if (token.kind != kind) {
            todo!("report this error")
        } else {
            self.lexer.next().unwrap();
        }
        Ok(())
    }

    fn parse_stmts(&mut self, stmts: &mut Vec<StmtNode>) -> Result<(), ParseError> {
        while let Some(token) = self.lexer.peek() {
            match token.kind {
                TokenKind::Return => self.parse_return_stmt(stmts)?,
                _ => todo!("report an error"),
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
        let mut lexer = Lexer::new("test", test_str);
        let mut parser = Parser::new(&mut lexer);
        let nodes = parser.parse();
        assert_eq!(
            ast(
                Return(ast(IntLit(69), Location { row: 1, col: 8 })),
                Location { row: 1, col: 1 }
            ),
            nodes[0]
        );
    }
}
