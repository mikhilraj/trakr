//! Kinds of references between symbols.

/*
Purpose: `EdgeKind` enumerates the closed set of edge kind cases the shared-contracts module
distinguishes. It belongs to the shared-contracts module, which holds the shared wire contracts
every crate agrees on - identity, limits, the MCP tool catalog, JSON encoding and the engine error
codes.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EdgeKind {
    /// A call or constructor invocation by name.
    Calls,
    /// An import / use of a module or item path.
    Imports,
}

impl EdgeKind {
    /*
    Purpose: The method `EdgeKind::as_str` converts the value str. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `&'static str`, a borrow tied to the receiver.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            EdgeKind::Calls => "calls",
            EdgeKind::Imports => "imports",
        }
    }

    /*
    Purpose: The method `EdgeKind::parse` parses the input. It belongs to the shared-contracts
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `&str`, borrowed for the duration of the call

    Returns: `Option<EdgeKind>`, which is `None` when there is nothing to return.
    */
    pub fn parse(value: &str) -> Option<EdgeKind> {
        match value {
            "calls" => Some(EdgeKind::Calls),
            "imports" => Some(EdgeKind::Imports),
            _ => None,
        }
    }
}
