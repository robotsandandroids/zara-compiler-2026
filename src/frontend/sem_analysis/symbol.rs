use crate::frontend::parser::ast::Type;
use utils::Location;

//store the value
#[derive(Debug, PartialEq, Clone)]
#[allow(dead_code)]
pub enum Value {
    Int(i64),
    Float(f64),
    String(String),
    Array(Vec<Value>),
    Stack(Vec<Value>),
}

//associated value for the stored info
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SymbolInfo {
    pub data_type: Type,
    pub value: Option<Value>,
    pub position: Location,
}
