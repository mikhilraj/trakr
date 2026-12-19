//! Kinds of definitions extracted from source.

/*
Purpose: `SymbolKind` enumerates the closed set of symbol kind cases the shared-contracts module
distinguishes. It belongs to the shared-contracts module, which holds the shared wire contracts
every crate agrees on - identity, limits, the MCP tool catalog, JSON encoding and the engine error
codes.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymbolKind {
    Function,
    Method,
    Class,
    Struct,
    Enum,
    Trait,
    Interface,
    Impl,
    Module,
    Constant,
    TypeAlias,
    Test,
}

impl SymbolKind {
    pub const ALL: [SymbolKind; 12] = [
        SymbolKind::Function,
        SymbolKind::Method,
        SymbolKind::Class,
        SymbolKind::Struct,
        SymbolKind::Enum,
        SymbolKind::Trait,
        SymbolKind::Interface,
        SymbolKind::Impl,
        SymbolKind::Module,
        SymbolKind::Constant,
        SymbolKind::TypeAlias,
        SymbolKind::Test,
    ];

    /*
    Purpose: The method `SymbolKind::as_str` converts the value str. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `&'static str`, a borrow tied to the receiver.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            SymbolKind::Function => "function",
            SymbolKind::Method => "method",
            SymbolKind::Class => "class",
            SymbolKind::Struct => "struct",
            SymbolKind::Enum => "enum",
            SymbolKind::Trait => "trait",
            SymbolKind::Interface => "interface",
            SymbolKind::Impl => "impl",
            SymbolKind::Module => "module",
            SymbolKind::Constant => "constant",
            SymbolKind::TypeAlias => "type_alias",
            SymbolKind::Test => "test",
        }
    }

    /*
    Purpose: The method `SymbolKind::parse` parses the input. It belongs to the shared-contracts
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `&str`, borrowed for the duration of the call

    Returns: `Option<SymbolKind>`, which is `None` when there is nothing to return.
    */
    pub fn parse(value: &str) -> Option<SymbolKind> {
        SymbolKind::ALL.into_iter().find(|k| k.as_str() == value)
    }

    /*
    Purpose: Function-like kinds own a foldable body. It belongs to the shared-contracts module,
    which holds the shared wire contracts every crate agrees on - identity, limits, the MCP tool
    catalog, JSON encoding and the engine error codes.

    Returns: `bool`, true when the condition holds and false otherwise.
    */
    pub fn is_callable(self) -> bool {
        matches!(
            self,
            SymbolKind::Function | SymbolKind::Method | SymbolKind::Test
        )
    }

    /*
    Purpose: Container kinds group members (methods) under them. It belongs to the shared-contracts
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Returns: `bool`, true when the condition holds and false otherwise.
    */
    pub fn is_container(self) -> bool {
        matches!(
            self,
            SymbolKind::Class
                | SymbolKind::Struct
                | SymbolKind::Enum
                | SymbolKind::Trait
                | SymbolKind::Interface
                | SymbolKind::Impl
                | SymbolKind::Module
        )
    }
}
