//! A byte budget bounds every rendered result (repo map, fold, docs, tool output).

use crate::constants::limits::MIN_BYTE_BUDGET;
use crate::errors::engine_error::{EngineError, ErrorCode};

/*
Purpose: `ByteBudget` is the byte budget type of the shared-contracts contracts layer. It belongs to
the shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ByteBudget(usize);

impl ByteBudget {
    /*
    Purpose: Validates a caller-supplied budget against `MIN_BYTE_BUDGET`. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `max_bytes` - the max bytes of type `usize`, taken by value

    Returns: `Result<ByteBudget, EngineError>`, carrying `ByteBudget` on success or `EngineError`
    when the operation is refused.

    Errors:
    - `EngineError` with code `ByteBudgetTooSmall`, returned when the byte budget too small case
      occurs
    */
    pub fn new(max_bytes: usize) -> Result<ByteBudget, EngineError> {
        if max_bytes < MIN_BYTE_BUDGET {
            return Err(EngineError::new(
                ErrorCode::ByteBudgetTooSmall,
                format!("byte budget {max_bytes} is below the minimum of {MIN_BYTE_BUDGET} bytes"),
            ));
        }
        Ok(ByteBudget(max_bytes))
    }

    /*
    Purpose: The method `ByteBudget::max_bytes` returns the max bytes. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `usize`, owned by the caller.
    */
    pub fn max_bytes(self) -> usize {
        self.0
    }

    /*
    Purpose: The method `ByteBudget::fits` reports whether `bytes` fits the value. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `bytes` - the bytes of type `usize`, taken by value

    Returns: `bool`, true when the condition holds and false otherwise.
    */
    pub fn fits(self, bytes: usize) -> bool {
        bytes <= self.0
    }
}
