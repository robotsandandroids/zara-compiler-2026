use std::collections::HashMap;
use std::fmt;

/// Zara's supported data types (tried to make it extensible for Week 9 Classes)
#[derive(Debug, Clone, PartialEq)]
pub enum ZaraType {
    Integer,
    Float,
    String,
    Array {
        element_type: Box<ZaraType>,
        size: Option<usize>,
    },
    Stack {
        element_type: Box<ZaraType>,
    },
    Void,
    /// Somehow Prepared for Week 9 OOP extension
    Class(String),
}

impl fmt::Display for ZaraType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ZaraType::Integer => write!(f, "Integer"),
            ZaraType::Float => write!(f, "Float"),
            ZaraType::String => write!(f, "String"),
            ZaraType::Array { element_type, size } => match size {
                Some(s) => write!(f, "Array<{}, {}>", element_type, s),
                None => write!(f, "Array<{}>", element_type),
            },
            ZaraType::Stack { element_type } => write!(f, "Stack<{}>", element_type),
            ZaraType::Void => write!(f, "Void"),
            ZaraType::Class(name) => write!(f, "Class({})", name),
        }
    }
}

/// To distinguish between variables, parameters, and subprograms (functions/methods)
#[derive(Debug, Clone, PartialEq)]
pub enum SymbolKind {
    Variable,
    Parameter,
    Subprogram {
        params: Vec<(String, ZaraType)>,
        return_type: ZaraType,
    },
}

/// Represents one entry in the Symbol Table
#[derive(Debug, Clone, PartialEq)]
pub struct Symbol {
    pub name: String,
    pub data_type: ZaraType,
    pub kind: SymbolKind,
    pub scope_level: usize,
    pub initialized: bool,
    pub value: Option<String>, // Useful for Week 1 demo & Week 8 constant folding
}

impl Symbol {
    pub fn new_variable(
        name: &str,
        data_type: ZaraType,
        initialized: bool,
        value: Option<String>,
    ) -> Self {
        Self {
            name: name.to_string(),
            data_type,
            kind: SymbolKind::Variable,
            scope_level: 0, // Automatically set on insertion
            initialized,
            value,
        }
    }

    pub fn new_subprogram(
        name: &str,
        params: Vec<(String, ZaraType)>,
        return_type: ZaraType,
    ) -> Self {
        Self {
            name: name.to_string(),
            data_type: return_type.clone(),
            kind: SymbolKind::Subprogram {
                params,
                return_type,
            },
            scope_level: 0,
            initialized: true,
            value: None,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum SymbolTableError {
    AlreadyDeclared(String),
    NotFound(String),
    CannotExitGlobalScope,
}

impl fmt::Display for SymbolTableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SymbolTableError::AlreadyDeclared(name) => {
                write!(
                    f,
                    "Semantic Error: Symbol '{}' is already declared in the current scope.",
                    name
                )
            }
            SymbolTableError::NotFound(name) => {
                write!(
                    f,
                    "Semantic Error: Symbol '{}' is not declared in any accessible scope.",
                    name
                )
            }
            SymbolTableError::CannotExitGlobalScope => {
                write!(f, "Internal Error: Attempted to exit the global scope.")
            }
        }
    }
}

impl std::error::Error for SymbolTableError {}

pub struct SymbolTable {
    /// Stack of scopes: index 0 is global, higher indices are nested blocks/subprograms
    scopes: Vec<HashMap<String, Symbol>>,
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self::new()
    }
}

impl SymbolTable {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    pub fn current_scope_level(&self) -> usize {
        self.scopes.len() - 1
    }

    /// Enter a new scope (like entering a function, method, or loop block)
    pub fn enter_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    /// Exit the current scope
    pub fn exit_scope(&mut self) -> Result<(), SymbolTableError> {
        if self.scopes.len() > 1 {
            self.scopes.pop();
            Ok(())
        } else {
            Err(SymbolTableError::CannotExitGlobalScope)
        }
    }

    /// 1. ADD: Insert a new symbol into the current (innermost) scope
    pub fn add(&mut self, mut symbol: Symbol) -> Result<(), SymbolTableError> {
        let level = self.current_scope_level();
        symbol.scope_level = level;

        let current_scope = self.scopes.last_mut().unwrap();
        if current_scope.contains_key(&symbol.name) {
            return Err(SymbolTableError::AlreadyDeclared(symbol.name));
        }

        current_scope.insert(symbol.name.clone(), symbol);
        Ok(())
    }

    /// 2. UPDATE: Modify an existing symbol's state (eg, initialization status & value)
    /// Search from innermost scope outward and update the nearest matching declaration.
    pub fn update(
        &mut self,
        name: &str,
        new_value: Option<String>,
        initialized: bool,
    ) -> Result<(), SymbolTableError> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some(symbol) = scope.get_mut(name) {
                symbol.value = new_value;
                symbol.initialized = initialized;
                return Ok(());
            }
        }
        Err(SymbolTableError::NotFound(name.to_string()))
    }

    /// 3. SEARCH: Check if a symbol exists in the current scope or any enclosing scope
    pub fn search(&self, name: &str) -> bool {
        self.retrieve(name).is_some()
    }

    /// Search *only* the current scope (useful for checking duplicate declarations)
    pub fn search_current_scope(&self, name: &str) -> bool {
        self.scopes.last().is_some_and(|s| s.contains_key(name))
    }

    /// 4. RETRIEVE: Fetch a reference to the symbol (from innermost scope outward)
    pub fn retrieve(&self, name: &str) -> Option<&Symbol> {
        for scope in self.scopes.iter().rev() {
            if let Some(symbol) = scope.get(name) {
                return Some(symbol);
            }
        }
        None
    }

    /// Pretty-prints the active scopes for Week 1 demonstration & debugging
    pub fn dump(&self) {
        println!("\n ZARA SYMBOL TABLE HERE WE GO! ");
        for (level, scope) in self.scopes.iter().enumerate() {
            let scope_name = if level == 0 { "GLOBAL" } else { "LOCAL" };
            println!("Scope Level {} ({}):", level, scope_name);
            if scope.is_empty() {
                println!("  <empty>");
            } else {
                for sym in scope.values() {
                    println!(
                        "  - Name: {:<15} | Type: {:<18} | Kind: {:?} | Init: {} | Val: {:?}",
                        sym.name, sym.data_type, sym.kind, sym.initialized, sym.value
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_search_retrieve_all_zara_types() {
        let mut st = SymbolTable::new();

        st.add(Symbol::new_variable("count", ZaraType::Integer, true, Some("10".into()))).unwrap();
        st.add(Symbol::new_variable("pi", ZaraType::Float, true, Some("3.14".into()))).unwrap();
        st.add(Symbol::new_variable("greeting", ZaraType::String, true, Some(""Hello"".into()))).unwrap();
        st.add(Symbol::new_variable(
            "nums",
            ZaraType::Array {
                element_type: Box::new(ZaraType::Integer),
                size: Some(3),
            },
            false,
            None,
        )).unwrap();
        st.add(Symbol::new_variable(
            "history",
            ZaraType::Stack {
                element_type: Box::new(ZaraType::String),
            },
            true,
            Some("[]".into()),
        )).unwrap();

        assert!(st.search("count"));
        assert!(st.search("pi"));
        assert!(st.search("greeting"));
        assert!(st.search("nums"));
        assert!(st.search("history"));
        assert!(!st.search("nonExistent"));

        let retrieved = st.retrieve("pi").unwrap();
        assert_eq!(retrieved.data_type, ZaraType::Float);
        assert_eq!(retrieved.value, Some("3.14".into()));
    }

    #[test]
    fn test_update_symbol() {
        let mut st = SymbolTable::new();
        st.add(Symbol::new_variable("x", ZaraType::Integer, false, None)).unwrap();

        st.update("x", Some("42".into()), true).unwrap();
        let sym = st.retrieve("x").unwrap();
        assert!(sym.initialized);
        assert_eq!(sym.value, Some("42".into()));

        let err = st.update("missing", Some("1".into()), true).unwrap_err();
        assert_eq!(err, SymbolTableError::NotFound("missing".into()));
    }

    #[test]
    fn test_scoping_and_shadowing() {
        let mut st = SymbolTable::new();
        st.add(Symbol::new_variable("limit", ZaraType::Integer, true, Some("100".into()))).unwrap();

        st.enter_scope();
        assert_eq!(st.current_scope_level(), 1);
        // Outer variable visible inside inner scope
        assert_eq!(st.retrieve("limit").unwrap().value, Some("100".into()));

        // Shadowing in inner scope
        st.add(Symbol::new_variable("limit", ZaraType::Integer, true, Some("50".into()))).unwrap();
        assert_eq!(st.retrieve("limit").unwrap().value, Some("50".into()));
        assert_eq!(st.retrieve("limit").unwrap().scope_level, 1);

        st.exit_scope().unwrap();
        // Global variable restored after exiting scope
        assert_eq!(st.retrieve("limit").unwrap().value, Some("100".into()));
        assert_eq!(st.retrieve("limit").unwrap().scope_level, 0);
    }

    #[test]
    fn test_duplicate_declaration_error() {
        let mut st = SymbolTable::new();
        st.add(Symbol::new_variable("a", ZaraType::Integer, false, None)).unwrap();
        let err = st.add(Symbol::new_variable("a", ZaraType::Float, false, None)).unwrap_err();
        assert_eq!(err, SymbolTableError::AlreadyDeclared("a".into()));
    }
}
