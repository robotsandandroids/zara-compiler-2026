#[derive(PartialEq, Debug, Clone)]
pub enum TokenKind {
    Amp,
    SemiColon,
    LBrack,
    RBrack,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Equal,
    EqualEqual,
    Bang,
    BangEqual,
    Plus,
    Star,
    Slash,
    Minus,
    Dot,
    Comma,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    String(String),
    Int(String),
    Float(String),
    Ident(String),
    Extends,
    Class,
    New,
    Impl,
    For,
    VoidT,
    FloatT,
    IntT,
    StringT,
    Fn,
    While,
    Archetype,
    Return,
    Eof,
    Illegal(char),
}

use utils::Location;

#[derive(PartialEq, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub pos: Location,
    /// Byte offset where this token starts in the source.
    pub offset: usize,
}
