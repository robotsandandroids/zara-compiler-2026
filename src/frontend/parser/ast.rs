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
    VarDecl {
        ty: Type,
        name: String,
        init: Option<ExprNode>,
    },
    TypeAlias {
        name: String,
        ty: Type,
    },
    Expr(ExprNode),
}

#[derive(Debug, PartialEq)]
pub enum ExprKind {
    IntLit(i64),
    FloatLit(f64),
    StringLit(String),
    Variable(String),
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

/// A type as it appears in a variable declaration.
#[derive(Debug, PartialEq, Clone)]
pub enum Type {
    Void,
    Int,
    Float,
    String,
    /// A user-defined type, such as a class or archetype name.
    Named(String),
    Pointer(Box<Type>),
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
