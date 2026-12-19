//! The engine error type and its stable code registry.
//!
//! Product codes are device-local (no HTTP status). `VALIDATION_FAILED` and `INTERNAL` are the
//! shared generic codes for malformed input and unexpected local failures.

use std::fmt;

/*
Purpose: `ErrorCode` enumerates the closed set of error code cases the shared-contracts module
distinguishes. It belongs to the shared-contracts module, which holds the shared wire contracts
every crate agrees on - identity, limits, the MCP tool catalog, JSON encoding and the engine error
codes.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    RepoNotIndexed,
    LanguageUnsupported,
    ParseFailed,
    SymbolNotFound,
    FoldNotFound,
    FoldStale,
    ByteBudgetTooSmall,
    GitUnavailable,
    LockfileNotFound,
    LockfileUnsupported,
    DependencySourceMissing,
    SpillNotFound,
    McpToolUnknown,
    HostNotDetected,
    ValidationFailed,
    Internal,
}

impl ErrorCode {
    pub const ALL: [ErrorCode; 16] = [
        ErrorCode::RepoNotIndexed,
        ErrorCode::LanguageUnsupported,
        ErrorCode::ParseFailed,
        ErrorCode::SymbolNotFound,
        ErrorCode::FoldNotFound,
        ErrorCode::FoldStale,
        ErrorCode::ByteBudgetTooSmall,
        ErrorCode::GitUnavailable,
        ErrorCode::LockfileNotFound,
        ErrorCode::LockfileUnsupported,
        ErrorCode::DependencySourceMissing,
        ErrorCode::SpillNotFound,
        ErrorCode::McpToolUnknown,
        ErrorCode::HostNotDetected,
        ErrorCode::ValidationFailed,
        ErrorCode::Internal,
    ];

    /*
    Purpose: The stable wire spelling. It belongs to the shared-contracts module, which holds the
    shared wire contracts every crate agrees on - identity, limits, the MCP tool catalog, JSON
    encoding and the engine error codes.

    Returns: `&'static str`, a borrow tied to the receiver.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::RepoNotIndexed => "REPO_NOT_INDEXED",
            ErrorCode::LanguageUnsupported => "LANGUAGE_UNSUPPORTED",
            ErrorCode::ParseFailed => "PARSE_FAILED",
            ErrorCode::SymbolNotFound => "SYMBOL_NOT_FOUND",
            ErrorCode::FoldNotFound => "FOLD_NOT_FOUND",
            ErrorCode::FoldStale => "FOLD_STALE",
            ErrorCode::ByteBudgetTooSmall => "BYTE_BUDGET_TOO_SMALL",
            ErrorCode::GitUnavailable => "GIT_UNAVAILABLE",
            ErrorCode::LockfileNotFound => "LOCKFILE_NOT_FOUND",
            ErrorCode::LockfileUnsupported => "LOCKFILE_UNSUPPORTED",
            ErrorCode::DependencySourceMissing => "DEPENDENCY_SOURCE_MISSING",
            ErrorCode::SpillNotFound => "SPILL_NOT_FOUND",
            ErrorCode::McpToolUnknown => "MCP_TOOL_UNKNOWN",
            ErrorCode::HostNotDetected => "HOST_NOT_DETECTED",
            ErrorCode::ValidationFailed => "VALIDATION_FAILED",
            ErrorCode::Internal => "INTERNAL",
        }
    }

    /*
    Purpose: The method `ErrorCode::parse` parses the input. It belongs to the shared-contracts
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `&str`, borrowed for the duration of the call

    Returns: `Option<ErrorCode>`, which is `None` when there is nothing to return.
    */
    pub fn parse(value: &str) -> Option<ErrorCode> {
        ErrorCode::ALL.into_iter().find(|c| c.as_str() == value)
    }
}

/*
Purpose: An engine failure - a stable code plus a human-readable message. It belongs to the
shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineError {
    pub code: ErrorCode,
    pub message: String,
}

impl EngineError {
    /*
    Purpose: The method `EngineError::new` constructs a new value. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `code` - the code of type `ErrorCode`, taken by value
    - `message` - the message of type `impl Into<String>`, accepted generically through `impl Trait`

    Returns: `EngineError`, owned by the caller.
    */
    pub fn new(code: ErrorCode, message: impl Into<String>) -> EngineError {
        EngineError {
            code,
            message: message.into(),
        }
    }

    /*
    Purpose: The method `EngineError::validation` computes the validation result from its arguments.
    It belongs to the shared-contracts module, which holds the shared wire contracts every crate
    agrees on - identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `message` - the message of type `impl Into<String>`, accepted generically through `impl Trait`

    Returns: `EngineError`, owned by the caller.
    */
    pub fn validation(message: impl Into<String>) -> EngineError {
        EngineError::new(ErrorCode::ValidationFailed, message)
    }

    /*
    Purpose: The method `EngineError::internal` computes the internal result from its arguments. It
    belongs to the shared-contracts module, which holds the shared wire contracts every crate agrees
    on - identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `message` - the message of type `impl Into<String>`, accepted generically through `impl Trait`

    Returns: `EngineError`, owned by the caller.
    */
    pub fn internal(message: impl Into<String>) -> EngineError {
        EngineError::new(ErrorCode::Internal, message)
    }
}

impl fmt::Display for EngineError {
    /*
    Purpose: The method `EngineError::fmt` computes the fmt result from its arguments. It belongs to
    the shared-contracts module, which holds the shared wire contracts every crate agrees on -
    identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `f` - the f of type `&mut fmt::Formatter<'_>`, borrowed for the duration of the call

    Returns: `fmt::Result`, owned by the caller.
    */
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.as_str(), self.message)
    }
}

impl std::error::Error for EngineError {}

/*
Purpose: The `tests` module holds `codes_round_trip_and_are_unique`. It belongs to the
shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
#[cfg(test)]
mod tests {
    use super::*;

    /*
    Purpose: Test `codes_round_trip_and_are_unique` checks that codes round trip and are unique. It
    belongs to the shared-contracts module, which holds the shared wire contracts every crate agrees
    on - identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.
    */
    #[test]
    fn codes_round_trip_and_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for code in ErrorCode::ALL {
            assert!(seen.insert(code.as_str()));
            assert_eq!(ErrorCode::parse(code.as_str()), Some(code));
        }
        let err = EngineError::new(ErrorCode::FoldStale, "file changed");
        assert_eq!(err.to_string(), "FOLD_STALE: file changed");
    }
}
