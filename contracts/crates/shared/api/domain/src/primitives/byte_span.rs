//! A half-open byte range `[start, end)` into a source file.

/*
Purpose: `ByteSpan` is the byte span type of the shared-contracts contracts layer. It belongs to the
shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ByteSpan {
    pub start: usize,
    pub end: usize,
}

impl ByteSpan {
    /*
    Purpose: The method `ByteSpan::new` constructs a new value. It belongs to the shared-contracts
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `start` - the start of type `usize`, taken by value
    - `end` - the end of type `usize`, taken by value

    Returns: `ByteSpan`, owned by the caller.
    */
    pub fn new(start: usize, end: usize) -> ByteSpan {
        ByteSpan {
            start,
            end: end.max(start),
        }
    }

    /*
    Purpose: The method `ByteSpan::len` returns the len. It belongs to the shared-contracts module,
    which holds the shared wire contracts every crate agrees on - identity, limits, the MCP tool
    catalog, JSON encoding and the engine error codes.

    Returns: `usize`, owned by the caller.
    */
    pub fn len(self) -> usize {
        self.end - self.start
    }

    /*
    Purpose: The method `ByteSpan::is_empty` reports whether the value is empty. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `bool`, true when the condition holds and false otherwise.
    */
    pub fn is_empty(self) -> bool {
        self.end == self.start
    }

    /*
    Purpose: The method `ByteSpan::contains` reports whether `other` contains the value. It belongs
    to the shared-contracts module, which holds the shared wire contracts every crate agrees on -
    identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `other` - the other of type `ByteSpan`, taken by value

    Returns: `bool`, true when the condition holds and false otherwise.
    */
    pub fn contains(self, other: ByteSpan) -> bool {
        self.start <= other.start && other.end <= self.end
    }

    /*
    Purpose: The method `ByteSpan::overlaps` computes the overlaps result from its arguments. It
    belongs to the shared-contracts module, which holds the shared wire contracts every crate agrees
    on - identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `other` - the other of type `ByteSpan`, taken by value

    Returns: `bool`, true when the condition holds and false otherwise.
    */
    pub fn overlaps(self, other: ByteSpan) -> bool {
        self.start < other.end && other.start < self.end
    }
}
