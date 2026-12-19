//! A content fingerprint for change detection and content-addressed handles.
//!
//! FNV-1a over the bytes, folded with the length; deterministic across runs and platforms.
//! It detects edits, not adversarial collisions.

/*
Purpose: `ContentHash` is the content hash type of the shared-contracts contracts layer. It belongs
to the shared-contracts module, which holds the shared wire contracts every crate agrees on -
identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContentHash(u64);

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

impl ContentHash {
    /*
    Purpose: The method `ContentHash::of` computes the of result from its arguments. It belongs to
    the shared-contracts module, which holds the shared wire contracts every crate agrees on -
    identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `bytes` - the bytes of type `&[u8]`, borrowed for the duration of the call

    Returns: `ContentHash`, owned by the caller.
    */
    pub fn of(bytes: &[u8]) -> ContentHash {
        let mut hash = FNV_OFFSET;
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(FNV_PRIME);
        }
        hash ^= bytes.len() as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
        ContentHash(hash)
    }

    /*
    Purpose: Hashes several parts with a separator so `("ab","c")` and `("a","bc")` differ. It
    belongs to the shared-contracts module, which holds the shared wire contracts every crate agrees
    on - identity, limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `parts` - the parts of type `&[&[u8]]`, borrowed for the duration of the call

    Returns: `ContentHash`, owned by the caller.
    */
    pub fn of_parts(parts: &[&[u8]]) -> ContentHash {
        let mut joined = Vec::new();
        for part in parts {
            joined.extend_from_slice(&(part.len() as u64).to_le_bytes());
            joined.extend_from_slice(part);
        }
        ContentHash::of(&joined)
    }

    /*
    Purpose: The method `ContentHash::to_hex` converts the value hex. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `String`, owned by the caller.
    */
    pub fn to_hex(self) -> String {
        format!("{:016x}", self.0)
    }

    /*
    Purpose: The method `ContentHash::from_hex` converts its input into this type. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `text` - the text of type `&str`, borrowed for the duration of the call

    Returns: `Option<ContentHash>`, which is `None` when there is nothing to return.
    */
    pub fn from_hex(text: &str) -> Option<ContentHash> {
        if text.len() != 16 {
            return None;
        }
        u64::from_str_radix(text, 16).ok().map(ContentHash)
    }
}

/*
Purpose: The `tests` module holds the unit tests of `content_hash.rs`: `is_stable_and_sensitive`. It
is compiled only under `cfg(test)`, so it is not part of the built library, and it reaches the
private items of the file through `use super::*`. Following the [test_code] rule, the test functions
inside it carry no item comments; their names say what they check. The tests build every value they
need in memory, call the items under test directly and compare the results with assertions, so a
failure points at the exact item and input that broke.
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_stable_and_sensitive() {
        let a = ContentHash::of(b"fn main() {}");
        assert_eq!(a, ContentHash::of(b"fn main() {}"));
        assert_ne!(a, ContentHash::of(b"fn main() { }"));
        assert_eq!(ContentHash::from_hex(&a.to_hex()), Some(a));
        assert_ne!(
            ContentHash::of_parts(&[b"ab", b"c"]),
            ContentHash::of_parts(&[b"a", b"bc"])
        );
    }
}
