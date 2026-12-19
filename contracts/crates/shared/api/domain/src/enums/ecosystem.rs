//! Package ecosystems whose lockfiles the dependency docs engine reads.

use super::language::Language;

/*
Purpose: `Ecosystem` enumerates the closed set of ecosystem cases the shared-contracts module
distinguishes. It belongs to the shared-contracts module, which holds the shared wire contracts
every crate agrees on - identity, limits, the MCP tool catalog, JSON encoding and the engine error
codes.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ecosystem {
    Cargo,
    Npm,
    Pypi,
    Gradle,
    SwiftPm,
}

impl Ecosystem {
    pub const ALL: [Ecosystem; 5] = [
        Ecosystem::Cargo,
        Ecosystem::Npm,
        Ecosystem::Pypi,
        Ecosystem::Gradle,
        Ecosystem::SwiftPm,
    ];

    /*
    Purpose: The method `Ecosystem::as_str` converts the value str. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `&'static str`, a borrow tied to the receiver.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            Ecosystem::Cargo => "cargo",
            Ecosystem::Npm => "npm",
            Ecosystem::Pypi => "pypi",
            Ecosystem::Gradle => "gradle",
            Ecosystem::SwiftPm => "swiftpm",
        }
    }

    /*
    Purpose: The method `Ecosystem::parse` parses the input. It belongs to the shared-contracts
    module, which holds the shared wire contracts every crate agrees on - identity, limits, the MCP
    tool catalog, JSON encoding and the engine error codes.

    Parameters:
    - `value` - the value of type `&str`, borrowed for the duration of the call

    Returns: `Option<Ecosystem>`, which is `None` when there is nothing to return.
    */
    pub fn parse(value: &str) -> Option<Ecosystem> {
        Ecosystem::ALL
            .into_iter()
            .find(|e| e.as_str().eq_ignore_ascii_case(value))
            .or_else(|| Language::parse(value).map(Ecosystem::for_language))
    }

    /*
    Purpose: The method `Ecosystem::language` returns the language. It belongs to the
    shared-contracts module, which holds the shared wire contracts every crate agrees on - identity,
    limits, the MCP tool catalog, JSON encoding and the engine error codes.

    Returns: `Language`, owned by the caller.
    */
    pub fn language(self) -> Language {
        match self {
            Ecosystem::Cargo => Language::Rust,
            Ecosystem::Npm => Language::TypeScript,
            Ecosystem::Pypi => Language::Python,
            Ecosystem::Gradle => Language::Kotlin,
            Ecosystem::SwiftPm => Language::Swift,
        }
    }

    /*
    Purpose: The method `Ecosystem::for_language` computes the for language result from its
    arguments. It belongs to the shared-contracts module, which holds the shared wire contracts
    every crate agrees on - identity, limits, the MCP tool catalog, JSON encoding and the engine
    error codes.

    Parameters:
    - `language` - the language of type `Language`, taken by value

    Returns: `Ecosystem`, owned by the caller.
    */
    pub fn for_language(language: Language) -> Ecosystem {
        match language {
            Language::Rust => Ecosystem::Cargo,
            Language::TypeScript => Ecosystem::Npm,
            Language::Python => Ecosystem::Pypi,
            Language::Kotlin => Ecosystem::Gradle,
            Language::Swift => Ecosystem::SwiftPm,
        }
    }
}
