use crate::frontend::parser::ast::Type;
use utils::Location;

//store the value
#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    String(String),
}

//associated value for the stored info
#[derive(Debug, Clone)]
pub struct SymbolInfo {
    pub data_type: Type,
    pub value: Option<Value>,
    pub position: Location,
}
