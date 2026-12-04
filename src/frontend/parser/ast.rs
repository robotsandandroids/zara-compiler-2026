use utils::Location;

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

pub type Program = Vec<DeclNode>;
pub type DeclNode = Node<DeclKind>;
pub type StmtNode = Node<StmtKind>;
pub type ExprNode = Node<ExprKind>;

#[derive(Debug, PartialEq)]
pub enum DeclKind {
    Function(FunctionDecl),
    TypeAlias { name: String, ty: Type },
}

#[derive(Debug, PartialEq)]
pub struct FunctionDecl {
    pub name: String,
    pub return_type: Type,
    pub params: Vec<Param>,
    /// `None` means this is a prototype ending in `;`.
    pub body: Option<StmtNode>,
}

#[derive(Debug, PartialEq)]
pub struct Param {
    pub ty: Type,
    pub name: String,
}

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
    Block(Vec<StmtNode>),
    If {
        condition: ExprNode,
        then_branch: Box<StmtNode>,
        else_branch: Option<Box<StmtNode>>,
    },
    While {
        condition: ExprNode,
        body: Box<StmtNode>,
    },
    DoWhile {
        body: Box<StmtNode>,
        condition: ExprNode,
    },
    For {
        init: Option<Box<StmtNode>>,
        condition: Option<ExprNode>,
        update: Option<ExprNode>,
        body: Box<StmtNode>,
    },
}

#[derive(Debug, PartialEq)]
pub enum ExprKind {
    IntLit(i64),
    FloatLit(f64),
    StringLit(String),
    Variable(String),
    Call {
        callee: Box<ExprNode>,
        args: Vec<ExprNode>,
    },
    Field {
        object: Box<ExprNode>,
        name: String,
    },
    Assign {
        target: Box<ExprNode>,
        value: Box<ExprNode>,
    },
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
