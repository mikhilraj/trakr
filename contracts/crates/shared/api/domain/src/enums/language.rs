//! The five indexed source languages.

/*
Purpose: A language the engine parses with Tree-sitter. It belongs to the shared-contracts module,
which holds the shared wire contracts every crate agrees on - identity, limits, the MCP tool
catalog, JSON encoding and the engine error codes.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Language {
    Rust,
    TypeScript,
    Python,
    Kotlin,
    Swift,
}

impl Language {
    pub const ALL: [Language; 5] = [
        Language::Rust,
        Language::TypeScript,
        Language::Python,
        Language::Kotlin,
        Language::Swift,
    ];

    /*
    Purpose: Detects the language from a file path's extension. It belongs to the shared-contracts
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call

    Returns: `Option<Language>`, which is `None` when there is nothing to return.
    */
    pub fn from_path(path: &str) -> Option<Language> {
        let name = path.rsplit('/').next().unwrap_or(path);
        let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
        match ext.as_str() {
            "rs" => Some(Language::Rust),
            "ts" | "tsx" | "mts" | "cts" => Some(Language::TypeScript),
            "py" | "pyi" => Some(Language::Python),
            "kt" | "kts" => Some(Language::Kotlin),
            "swift" => Some(Language::Swift),
            _ => None,
        }
    }

    /*
    Purpose: The method `Language::as_str` converts the value str. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `&'static str`, a borrow tied to the receiver.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            Language::Rust => "rust",
            Language::TypeScript => "typescript",
            Language::Python => "python",
            Language::Kotlin => "kotlin",
            Language::Swift => "swift",
        }
    }

    /*
    Purpose: The method `Language::parse` parses the input. It belongs to the shared-contracts
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `&str`, borrowed for the duration of the call

    Returns: `Option<Language>`, which is `None` when there is nothing to return.
    */
    pub fn parse(value: &str) -> Option<Language> {
        Language::ALL
            .into_iter()
            .find(|l| l.as_str().eq_ignore_ascii_case(value))
    }

    /*
    Purpose: The line-comment opener used for fold stubs. It belongs to the shared-contracts module,
    which holds the shared wire contracts every crate agrees on - identity, limits, the MCP tool
    catalog, JSON encoding and the engine error codes.

    Returns: `&'static str`, a borrow tied to the receiver.
    */
    pub fn line_comment(self) -> &'static str {
        match self {
            Language::Python => "#",
            _ => "//",
        }
    }
}

/*
Purpose: The `tests` module holds the unit tests of `language.rs`: `detects_every_extension`. It is
compiled only under `cfg(test)`, so it is not part of the built library, and it reaches the private
items of the file through `use super::*`. Following the [test_code] rule, the test functions inside
it carry no item comments; their names say what they check. The tests build every value they need in
memory, call the items under test directly and compare the results with assertions, so a failure
points at the exact item and input that broke.
*/
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_every_extension() {
        assert_eq!(Language::from_path("src/a.rs"), Some(Language::Rust));
        assert_eq!(
            Language::from_path("web/App.tsx"),
            Some(Language::TypeScript)
        );
        assert_eq!(
            Language::from_path("types/x.d.ts"),
            Some(Language::TypeScript)
        );
        assert_eq!(Language::from_path("pkg/stub.pyi"), Some(Language::Python));
        assert_eq!(
            Language::from_path("build.gradle.kts"),
            Some(Language::Kotlin)
        );
        assert_eq!(
            Language::from_path("Sources/A.swift"),
            Some(Language::Swift)
        );
        assert_eq!(Language::from_path("README.md"), None);
        assert_eq!(Language::from_path("Makefile"), None);
        assert_eq!(Language::parse("Kotlin"), Some(Language::Kotlin));
    }
}
