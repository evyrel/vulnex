# Rust coverage

Rust syntax is parsed with tree-sitter. The checks do not expand macros, resolve types or evaluate conditional compilation. A file with a parse error is excluded. Every row has positive and negative tests in the quality crate. Counts refer to the snapshot.

| ID | Category | Evidence | Interpretation and limits |
| --- | --- | --- | --- |
| RS-LENGTH@1 | Quality | Function spans more than the selected number of lines | Low severity, high count confidence. Includes comments and blank lines. |
| RS-PARAMS@1 | Quality | More than six explicit parameter nodes | Low severity, high count confidence. Excludes self and variadics. External signatures may be fixed. |
| RS-PARSE-DISCARD@1 | Quality | Wildcard let binding of a method call named parse | Informational. A custom method may return another type. Other ways of discarding results are outside coverage. |
| RS-UNSAFE-REVIEW@1 | Security | Explicit unsafe block | Informational inventory for manual review. Does not evaluate invariants or classify a vulnerability. |
| RS-DEBUG-OUTPUT@1 | Security | An invocation spelled dbg!, std::dbg! or ::std::dbg! | Informational privacy review. Does not inspect secrets or prove disclosure. Shadowing and aliases affect coverage. |
| RS-MODULE-WIDTH@1 | Architecture | More than eight direct module declarations in one source file or declaration list | Low severity, high count confidence. Includes mutually exclusive configurations. Measures declaration count only. |

The architecture profile also computes a per-lockfile graph and counts cyclic components. The dependencies profile checks a limited [local advisory catalog](advisories.md). No C, C++ or Go coverage. No secret extraction or source excerpts.

Fingerprints use masked file identity, rule and syntax bytes. Moving unchanged code down preserves identity. Editing its contents can change identity. Identical functions in the same file can share a fingerprint.
