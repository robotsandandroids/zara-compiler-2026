use utils::Location;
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
    Binary {
        op: BinaryOp,
        left: Box<ExprNode>,
        right: Box<ExprNode>,
    },
    Unary {
        op: UnaryOp,
        expr: Box<ExprNode>,
    },
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum UnaryOp {
    Neg,
    Not,
}
