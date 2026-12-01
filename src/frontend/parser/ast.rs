use crate::frontend::lexer::token::Location;
//TODO: file info

#[derive(Debug, PartialEq)]
pub struct Node<K> {
    pub kind: K,
    pub pos: Location,
}

impl<K> Node<K> {
    pub fn new(kind: K, pos: Location) -> Self {
        Self { kind, pos }
    }
}

pub type StmtNode = Node<StmtKind>;
pub type ExprNode = Node<ExprKind>;

#[derive(Debug, PartialEq)]
pub enum StmtKind {
    Return(ExprNode),
}

#[derive(Debug, PartialEq)]
pub enum ExprKind {
    IntLit(i64),
    FloatLit(f64),
}
