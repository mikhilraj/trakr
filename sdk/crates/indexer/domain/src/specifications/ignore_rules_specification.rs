//! Gitignore semantics for the source walk: `*`, `?`, `[...]`, `**`, leading `/` anchors,
//! trailing `/` directory-only patterns and `!` negation, with the last match winning.
//! Nested `.gitignore` files apply below their own directory.

use shared_api_domain::identity::STATE_DIR;

/// Directory names never walked: VCS data, build output, dependency trees and engine state.
const ALWAYS_SKIPPED: [&str; 9] = [
    ".git",
    "target",
    "node_modules",
    STATE_DIR,
    ".venv",
    ".build",
    ".gradle",
    "__pycache__",
    ".hg",
];

/*
Purpose: `Pattern` is the pattern type of the indexer domain layer. It belongs to the indexer
module, which walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index. It sits in the domain layer, which holds pure types and
rules and performs no I/O. This keeps the behaviour of `Pattern` explicit for every caller in the
indexer module. The indexer module walks the workspace, parses supported source files with
tree-sitter and records their symbols and references in the local index.

Business Rules:
- `Pattern` keeps the indexer module rules in one place so every caller applies them the same way
- `Pattern` stays deterministic for the same inputs so repeated agent requests give the same answer

Evaluation Criteria:
- `Pattern` performs no runtime validation; typed inputs carry every invariant

Usage Context:
- called by the indexer application services when a request needs pattern
- used in tests to exercise pattern without the full engine

Composability:
- `Pattern` keeps the indexer module rules in one place so every caller applies them the same way
- `Pattern` stays deterministic for the same inputs so repeated agent requests give the same answer

Fields: `Pattern` has `base` (`String`), `glob` (`Vec<char>`), `negated` (`bool`), `dir_only`
(`bool`), `anchored` (`bool`). Each field is set once at construction and read through the value
afterwards. This keeps the behaviour of `Pattern` explicit for every caller in the indexer module.

Generics: No generic type parameters are declared; every type in the signature of `Pattern` is
concrete and fixed at compile time.
Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in `Pattern` to its
receiver or argument.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone)]
struct Pattern {
    /// Directory of the `.gitignore` that declared it, `""` at the root.
    base: String,
    glob: Vec<char>,
    negated: bool,
    dir_only: bool,
    anchored: bool,
}

/*
Purpose: An ordered set of ignore patterns. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index. It sits in the domain layer, which holds pure types and rules and performs no
I/O. This keeps the behaviour of `IgnoreRules` explicit for every caller in the indexer module. The
indexer module walks the workspace, parses supported source files with tree-sitter and records their
symbols and references in the local index.

Business Rules:
- `IgnoreRules` keeps the indexer module rules in one place so every caller applies them the same
  way
- `IgnoreRules` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Evaluation Criteria:
- `IgnoreRules` performs no runtime validation; typed inputs carry every invariant

Usage Context:
- called by the indexer application services when a request needs ignore rules
- used in tests to exercise ignore rules without the full engine

Composability:
- `IgnoreRules` keeps the indexer module rules in one place so every caller applies them the same
  way
- `IgnoreRules` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Fields: `IgnoreRules` has `patterns` (`Vec<Pattern>`). Each field is set once at construction and
read through the value afterwards. This keeps the behaviour of `IgnoreRules` explicit for every
caller in the indexer module.

Generics: No generic type parameters are declared; every type in the signature of `IgnoreRules` is
concrete and fixed at compile time.
Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in `IgnoreRules` to
its receiver or argument.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, Default)]
pub struct IgnoreRules {
    patterns: Vec<Pattern>,
}

impl IgnoreRules {
    /*
    Purpose: The method `IgnoreRules::new` constructs a new value. It belongs to the indexer module,
    which walks the workspace, parses supported source files with tree-sitter and records their
    symbols and references in the local index. It sits in the domain layer, which holds pure types
    and rules and performs no I/O.

    Algorithm: `IgnoreRules::new` reads its inputs, applies the indexer rules in a fixed order and
    returns the first decisive result, so the outcome depends only on the inputs. This keeps the
    behaviour of `IgnoreRules::new` explicit for every caller in the indexer module.

    Business Rules Applied:
    - `IgnoreRules::new` keeps the indexer module rules in one place so every caller applies them
      the same way
    - `IgnoreRules::new` stays deterministic for the same inputs so repeated agent requests give the
      same answer

    Validation Steps:
    - `IgnoreRules::new` performs no runtime validation; typed inputs carry every invariant
    - `IgnoreRules::new` applies the same rule on every call, independent of call order

    Side Effects:
    - `IgnoreRules::new` performs no I/O and changes no shared state

    Parameters: None. `IgnoreRules::new` takes no arguments.

    Returns: `IgnoreRules`, owned by the caller.

    Error Handling: `IgnoreRules::new` has no failure path that returns an error; inputs that cannot
    be handled fall back to a well-defined default value. This keeps the behaviour of
    `IgnoreRules::new` explicit for every caller in the indexer module.

    Performance: `IgnoreRules::new` runs in constant time apart from the allocation of the value it
    returns. No background threads or caches are created by this item.

    Business Impact: `IgnoreRules::new` keeps the indexer module rules in one place so every caller
    applies them the same way. `IgnoreRules::new` stays deterministic for the same inputs so
    repeated agent requests give the same answer.

    Generics: No generic type parameters are declared; every type in the signature of
    `IgnoreRules::new` is concrete and fixed at compile time.
    Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in
    `IgnoreRules::new` to its receiver or argument.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new() -> IgnoreRules {
        IgnoreRules::default()
    }

    /*
    Purpose: Adds the patterns of a `.gitignore` located in `base_dir` (`""` for the root). Add
    parents before children so deeper files take precedence. It belongs to the indexer module, which
    walks the workspace, parses supported source files with tree-sitter and records their symbols
    and references in the local index.

    Algorithm: `IgnoreRules::add_gitignore` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs. This
    keeps the behaviour of `IgnoreRules::add_gitignore` explicit for every caller in the indexer
    module.

    Business Rules Applied:
    - `IgnoreRules::add_gitignore` keeps the indexer module rules in one place so every caller
      applies them the same way
    - `IgnoreRules::add_gitignore` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps:
    - Check `line.is_empty() || line.starts_with('#')` and take the early branch when it holds.
    - Check `rest.is_empty()` and take the early branch when it holds.

    Side Effects:
    - mutates the receiver in place

    Parameters:
    - `base_dir` - the base dir of type `&str`, borrowed for the duration of the call
    - `content` - the content of type `&str`, borrowed for the duration of the call

    Returns: None. `IgnoreRules::add_gitignore` returns unit and reports its outcome through its
    side effects.

    Error Handling: `IgnoreRules::add_gitignore` has no failure path that returns an error; inputs
    that cannot be handled fall back to a well-defined default value. This keeps the behaviour of
    `IgnoreRules::add_gitignore` explicit for every caller in the indexer module.

    Performance: `IgnoreRules::add_gitignore` runs in time linear in the size of its input
    collections and allocates only the values it returns. No background threads or caches are
    created by this item.

    Business Impact: `IgnoreRules::add_gitignore` keeps the indexer module rules in one place so
    every caller applies them the same way. `IgnoreRules::add_gitignore` stays deterministic for the
    same inputs so repeated agent requests give the same answer.

    Generics: No generic type parameters are declared; every type in the signature of
    `IgnoreRules::add_gitignore` is concrete and fixed at compile time.
    Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in
    `IgnoreRules::add_gitignore` to its receiver or argument.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn add_gitignore(&mut self, base_dir: &str, content: &str) {
        for raw in content.lines() {
            let line = raw.trim_end_matches('\r');
            let line = trim_unescaped_trailing_spaces(line);
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (negated, rest) = match line.strip_prefix('!') {
                Some(rest) => (true, rest),
                None => (false, line.strip_prefix('\\').unwrap_or(line)),
            };
            let (dir_only, rest) = match rest.strip_suffix('/') {
                Some(rest) => (true, rest),
                None => (false, rest),
            };
            if rest.is_empty() {
                continue;
            }
            let anchored = rest.contains('/');
            let rest = rest.strip_prefix('/').unwrap_or(rest);
            self.patterns.push(Pattern {
                base: base_dir.trim_matches('/').to_string(),
                glob: rest.chars().collect(),
                negated,
                dir_only,
                anchored,
            });
        }
    }

    /*
    Purpose: Whether the repository-relative `path` is excluded from the walk. It belongs to the
    indexer module, which walks the workspace, parses supported source files with tree-sitter and
    records their symbols and references in the local index. It sits in the domain layer, which
    holds pure types and rules and performs no I/O.

    Algorithm: `IgnoreRules::is_ignored` reads its inputs, applies the indexer rules in a fixed
    order and returns the first decisive result, so the outcome depends only on the inputs. This
    keeps the behaviour of `IgnoreRules::is_ignored` explicit for every caller in the indexer
    module.

    Business Rules Applied:
    - `IgnoreRules::is_ignored` keeps the indexer module rules in one place so every caller applies
      them the same way
    - `IgnoreRules::is_ignored` stays deterministic for the same inputs so repeated agent requests
      give the same answer

    Validation Steps:
    - Check `is_dir && ALWAYS_SKIPPED.contains(&name)` and take the early branch when it holds.
    - Check `pattern.dir_only && !is_dir` and take the early branch when it holds.
    - Check `pattern.base.is_empty()` and take the early branch when it holds.
    - Check `pattern.anchored` and take the early branch when it holds.

    Side Effects:
    - `IgnoreRules::is_ignored` performs no I/O and changes no shared state

    Parameters:
    - `path` - the path of type `&str`, borrowed for the duration of the call
    - `is_dir` - the is dir of type `bool`, taken by value

    Returns: `bool`, true when the condition holds and false otherwise.

    Error Handling: `IgnoreRules::is_ignored` has no failure path that returns an error; inputs that
    cannot be handled fall back to a well-defined default value. This keeps the behaviour of
    `IgnoreRules::is_ignored` explicit for every caller in the indexer module.

    Performance: `IgnoreRules::is_ignored` runs in time linear in the size of its input collections
    and allocates only the values it returns. No background threads or caches are created by this
    item.

    Business Impact: `IgnoreRules::is_ignored` keeps the indexer module rules in one place so every
    caller applies them the same way. `IgnoreRules::is_ignored` stays deterministic for the same
    inputs so repeated agent requests give the same answer.

    Generics: No generic type parameters are declared; every type in the signature of
    `IgnoreRules::is_ignored` is concrete and fixed at compile time.
    Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in
    `IgnoreRules::is_ignored` to its receiver or argument.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn is_ignored(&self, path: &str, is_dir: bool) -> bool {
        let name = path.rsplit('/').next().unwrap_or(path);
        if is_dir && ALWAYS_SKIPPED.contains(&name) {
            return true;
        }
        let mut ignored = false;
        for pattern in &self.patterns {
            if pattern.dir_only && !is_dir {
                continue;
            }
            let rel = if pattern.base.is_empty() {
                path
            } else if let Some(rest) = path
                .strip_prefix(pattern.base.as_str())
                .and_then(|r| r.strip_prefix('/'))
            {
                rest
            } else {
                continue;
            };
            let subject: Vec<char> = if pattern.anchored {
                rel.chars().collect()
            } else {
                rel.rsplit('/').next().unwrap_or(rel).chars().collect()
            };
            if glob_match(&pattern.glob, &subject) {
                ignored = !pattern.negated;
            }
        }
        ignored
    }
}

/*
Purpose: The function `trim_unescaped_trailing_spaces` computes the trim unescaped trailing spaces
result from its arguments. It belongs to the indexer module, which walks the workspace, parses
supported source files with tree-sitter and records their symbols and references in the local index.
It sits in the domain layer, which holds pure types and rules and performs no I/O.

Business Rules Applied:
- `trim_unescaped_trailing_spaces` keeps the indexer module rules in one place so every caller
  applies them the same way
- `trim_unescaped_trailing_spaces` stays deterministic for the same inputs so repeated agent
  requests give the same answer

Validation Steps:
- Check `end >= 2 && line.as_bytes()[end - 2] == b'\\'` and take the early branch when it holds.
- `trim_unescaped_trailing_spaces` applies the same rule on every call, independent of call order

Parameters:
- `line` - the line of type `&str`, borrowed for the duration of the call

Returns: `&str`, a borrow tied to the receiver. The caller owns the returned value and may keep it
after `trim_unescaped_trailing_spaces` ends.

Generics: No generic type parameters are declared; every type in the signature of
`trim_unescaped_trailing_spaces` is concrete and fixed at compile time.
Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in
`trim_unescaped_trailing_spaces` to its receiver or argument.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn trim_unescaped_trailing_spaces(line: &str) -> &str {
    let mut end = line.len();
    while end > 0 && line.as_bytes()[end - 1] == b' ' {
        if end >= 2 && line.as_bytes()[end - 2] == b'\\' {
            break;
        }
        end -= 1;
    }
    &line[..end]
}

/*
Purpose: Matches a gitignore glob against a path; `*` and `?` never cross `/`, `**` does. It belongs
to the indexer module, which walks the workspace, parses supported source files with tree-sitter and
records their symbols and references in the local index. It sits in the domain layer, which holds
pure types and rules and performs no I/O.

Business Rules Applied:
- `glob_match` keeps the indexer module rules in one place so every caller applies them the same way
- `glob_match` stays deterministic for the same inputs so repeated agent requests give the same
  answer

Validation Steps:
- Check `glob.get(1) == Some(&'*') =>` and take the early branch when it holds.
- Check `glob.get(2) == Some(&'/')` and take the early branch when it holds.
- Check `rest.is_empty()` and take the early branch when it holds.
- Check `glob_match(rest, &text[i..])` and take the early branch when it holds.

Parameters:
- `glob` - the glob of type `&[char]`, borrowed for the duration of the call
- `text` - the text of type `&[char]`, borrowed for the duration of the call

Returns: `bool`, true when the condition holds and false otherwise. The caller owns the returned
value and may keep it after `glob_match` ends.

Generics: No generic type parameters are declared; every type in the signature of `glob_match` is
concrete and fixed at compile time.
Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in `glob_match` to
its receiver or argument.

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn glob_match(glob: &[char], text: &[char]) -> bool {
    match glob.first() {
        None => text.is_empty(),
        Some('*') if glob.get(1) == Some(&'*') => {
            // `**/` matches zero or more leading directories; a bare `**` matches everything.
            let rest = if glob.get(2) == Some(&'/') {
                &glob[3..]
            } else {
                &glob[2..]
            };
            if rest.is_empty() {
                return true;
            }
            (0..=text.len()).any(|i| (i == 0 || text[i - 1] == '/') && glob_match(rest, &text[i..]))
        }
        Some('*') => {
            let rest = &glob[1..];
            for i in 0..=text.len() {
                if glob_match(rest, &text[i..]) {
                    return true;
                }
                if i < text.len() && text[i] == '/' {
                    break;
                }
            }
            false
        }
        Some('?') => !text.is_empty() && text[0] != '/' && glob_match(&glob[1..], &text[1..]),
        Some('[') => {
            let Some(close) = glob.iter().skip(1).position(|&c| c == ']').map(|p| p + 1) else {
                return !text.is_empty() && text[0] == '[' && glob_match(&glob[1..], &text[1..]);
            };
            if text.is_empty() || text[0] == '/' {
                return false;
            }
            let class = &glob[1..close];
            let (negate, class) = match class.first() {
                Some('!' | '^') => (true, &class[1..]),
                _ => (false, class),
            };
            let c = text[0];
            let mut hit = false;
            let mut i = 0;
            while i < class.len() {
                if i + 2 < class.len() && class[i + 1] == '-' {
                    if class[i] <= c && c <= class[i + 2] {
                        hit = true;
                    }
                    i += 3;
                } else {
                    if class[i] == c {
                        hit = true;
                    }
                    i += 1;
                }
            }
            hit != negate && glob_match(&glob[close + 1..], &text[1..])
        }
        Some('\\') if glob.len() > 1 => {
            !text.is_empty() && text[0] == glob[1] && glob_match(&glob[2..], &text[1..])
        }
        Some(&c) => !text.is_empty() && text[0] == c && glob_match(&glob[1..], &text[1..]),
    }
}

/*
Module Title: Indexer Domain Tests

Module Description: The `tests` module holds `rules`, `always_skips_vcs_build_and_dependency_dirs`,
`basename_globs_match_at_any_depth`, `anchored_and_double_star_patterns`,
`negation_and_classes_and_nested_files`. It belongs to the indexer module, which walks the
workspace, parses supported source files with tree-sitter and records their symbols and references
in the local index.

Domain Responsibility:
- `tests` gathers the tests items of the indexer domain crate under one path
- `tests` keeps each tests item in its own file so every item has one home

Key Specifications:
- `rules` - the rules item
- `always_skips_vcs_build_and_dependency_dirs` - the always skips vcs build and dependency dirs item
- `basename_globs_match_at_any_depth` - the basename globs match at any depth item
- `anchored_and_double_star_patterns` - the anchored and double star patterns item
- `negation_and_classes_and_nested_files` - the negation and classes and nested files item

Business Rules:
- items under `tests` depend only on the layers below the domain layer
- each file under `tests` holds one primary item named after the file

Composability:
- `tests` gathers the tests items of the indexer domain crate under one path
- `tests` keeps each tests item in its own file so every item has one home

Architecture Layer: Domain layer
Bounded Context: Indexer context
Team: Engine maintainers

Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: 19th-Dec-2026
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[cfg(test)]
mod tests {
    use super::*;

    /*
    Purpose: Test `rules` checks that rules. It belongs to the indexer module, which walks the
    workspace, parses supported source files with tree-sitter and records their symbols and
    references in the local index. It sits in the domain layer, which holds pure types and rules and
    performs no I/O.

    Business Rules Applied:
    - `rules` keeps the indexer module rules in one place so every caller applies them the same way
    - `rules` stays deterministic for the same inputs so repeated agent requests give the same
      answer

    Validation Steps:
    - `rules` performs no runtime validation; typed inputs carry every invariant
    - `rules` applies the same rule on every call, independent of call order

    Parameters:
    - `content` - the content of type `&str`, borrowed for the duration of the call

    Returns: `IgnoreRules`, owned by the caller. The caller owns the returned value and may keep it
    after `rules` ends.

    Generics: No generic type parameters are declared; every type in the signature of `rules` is
    concrete and fixed at compile time.
    Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in `rules` to its
    receiver or argument.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn rules(content: &str) -> IgnoreRules {
        let mut rules = IgnoreRules::new();
        rules.add_gitignore("", content);
        rules
    }

    /*
    Purpose: Test `always_skips_vcs_build_and_dependency_dirs` checks that always skips vcs build
    and dependency dirs. It belongs to the indexer module, which walks the workspace, parses
    supported source files with tree-sitter and records their symbols and references in the local
    index. It sits in the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `always_skips_vcs_build_and_dependency_dirs` keeps the indexer module rules in one place so
      every caller applies them the same way
    - `always_skips_vcs_build_and_dependency_dirs` stays deterministic for the same inputs so
      repeated agent requests give the same answer

    Validation Steps:
    - `always_skips_vcs_build_and_dependency_dirs` performs no runtime validation; typed inputs
      carry every invariant
    - `always_skips_vcs_build_and_dependency_dirs` applies the same rule on every call, independent
      of call order

    Parameters: None. `always_skips_vcs_build_and_dependency_dirs` takes no arguments.

    Returns: None. `always_skips_vcs_build_and_dependency_dirs` returns unit and reports its outcome
    through its side effects.

    Generics: No generic type parameters are declared; every type in the signature of
    `always_skips_vcs_build_and_dependency_dirs` is concrete and fixed at compile time.
    Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in
    `always_skips_vcs_build_and_dependency_dirs` to its receiver or argument.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    #[test]
    fn always_skips_vcs_build_and_dependency_dirs() {
        let rules = IgnoreRules::new();
        for dir in [
            ".git",
            "target",
            "node_modules",
            STATE_DIR,
            "web/node_modules",
        ] {
            assert!(rules.is_ignored(dir, true), "{dir}");
        }
        assert!(!rules.is_ignored("src", true));
        assert!(!rules.is_ignored("target.rs", false));
    }

    /*
    Purpose: Test `basename_globs_match_at_any_depth` checks that basename globs match at any depth.
    It belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the domain
    layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `basename_globs_match_at_any_depth` keeps the indexer module rules in one place so every
      caller applies them the same way
    - `basename_globs_match_at_any_depth` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps:
    - `basename_globs_match_at_any_depth` performs no runtime validation; typed inputs carry every
      invariant
    - `basename_globs_match_at_any_depth` applies the same rule on every call, independent of call
      order

    Parameters: None. `basename_globs_match_at_any_depth` takes no arguments.

    Returns: None. `basename_globs_match_at_any_depth` returns unit and reports its outcome through
    its side effects.

    Generics: No generic type parameters are declared; every type in the signature of
    `basename_globs_match_at_any_depth` is concrete and fixed at compile time.
    Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in
    `basename_globs_match_at_any_depth` to its receiver or argument.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    #[test]
    fn basename_globs_match_at_any_depth() {
        let rules = rules("*.log\n# comment\n\nbuild/\n");
        assert!(rules.is_ignored("a/b/debug.log", false));
        assert!(rules.is_ignored("build", true));
        assert!(rules.is_ignored("x/build", true));
        assert!(!rules.is_ignored("build", false));
        assert!(!rules.is_ignored("src/main.rs", false));
    }

    /*
    Purpose: Test `anchored_and_double_star_patterns` checks that anchored and double star patterns.
    It belongs to the indexer module, which walks the workspace, parses supported source files with
    tree-sitter and records their symbols and references in the local index. It sits in the domain
    layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `anchored_and_double_star_patterns` keeps the indexer module rules in one place so every
      caller applies them the same way
    - `anchored_and_double_star_patterns` stays deterministic for the same inputs so repeated agent
      requests give the same answer

    Validation Steps:
    - `anchored_and_double_star_patterns` performs no runtime validation; typed inputs carry every
      invariant
    - `anchored_and_double_star_patterns` applies the same rule on every call, independent of call
      order

    Parameters: None. `anchored_and_double_star_patterns` takes no arguments.

    Returns: None. `anchored_and_double_star_patterns` returns unit and reports its outcome through
    its side effects.

    Generics: No generic type parameters are declared; every type in the signature of
    `anchored_and_double_star_patterns` is concrete and fixed at compile time.
    Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in
    `anchored_and_double_star_patterns` to its receiver or argument.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    #[test]
    fn anchored_and_double_star_patterns() {
        let rules = rules("/dist\ndocs/**/*.gen.ts\n**/fixtures\n");
        assert!(rules.is_ignored("dist", true));
        assert!(!rules.is_ignored("pkg/dist", true));
        assert!(rules.is_ignored("docs/a/b/x.gen.ts", false));
        assert!(rules.is_ignored("docs/x.gen.ts", false));
        assert!(rules.is_ignored("deep/tree/fixtures", true));
    }

    /*
    Purpose: Test `negation_and_classes_and_nested_files` checks that negation and classes and
    nested files. It belongs to the indexer module, which walks the workspace, parses supported
    source files with tree-sitter and records their symbols and references in the local index. It
    sits in the domain layer, which holds pure types and rules and performs no I/O.

    Business Rules Applied:
    - `negation_and_classes_and_nested_files` keeps the indexer module rules in one place so every
      caller applies them the same way
    - `negation_and_classes_and_nested_files` stays deterministic for the same inputs so repeated
      agent requests give the same answer

    Validation Steps:
    - `negation_and_classes_and_nested_files` performs no runtime validation; typed inputs carry
      every invariant
    - `negation_and_classes_and_nested_files` applies the same rule on every call, independent of
      call order

    Parameters: None. `negation_and_classes_and_nested_files` takes no arguments.

    Returns: None. `negation_and_classes_and_nested_files` returns unit and reports its outcome
    through its side effects.

    Generics: No generic type parameters are declared; every type in the signature of
    `negation_and_classes_and_nested_files` is concrete and fixed at compile time.
    Lifetimes: No explicit lifetime parameters; lifetime elision ties every borrow in
    `negation_and_classes_and_nested_files` to its receiver or argument.

    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: 19th-Dec-2026
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    #[test]
    fn negation_and_classes_and_nested_files() {
        let mut rules = rules("*.py\n!keep.py\nfile[0-9].rs\n");
        rules.add_gitignore("pkg", "local.ts\n");
        assert!(rules.is_ignored("a.py", false));
        assert!(!rules.is_ignored("keep.py", false));
        assert!(rules.is_ignored("file7.rs", false));
        assert!(!rules.is_ignored("filex.rs", false));
        assert!(rules.is_ignored("pkg/local.ts", false));
        assert!(!rules.is_ignored("local.ts", false));
    }
}
