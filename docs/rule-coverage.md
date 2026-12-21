# Rust coverage

Rust syntax is parsed with tree-sitter. The checks do not expand macros, resolve types or evaluate conditional compilation. A file with a parse error is excluded. Every row has positive and negative tests in the quality crate. Counts refer to the snapshot.

| ID | Category | Evidence | Interpretation and limits |
| --- | --- | --- | --- |
| RS-LENGTH@1 | Quality | Function spans more than the selected number of lines | Low severity, high count confidence. Includes comments and blank lines. |
| RS-PARAMS@1 | Quality | More than six explicit parameter nodes | Low severity, high count confidence. Excludes self and variadics. External signatures may be fixed. |
| RS-PARSE-DISCARD@1 | Quality | Wildcard let binding of a method call named parse | Informational. A custom method may return another type. Other ways of discarding results are outside coverage. |
| RS-INITIAL-OVERWRITE@1 | Quality | A mutable scalar initializer is overwritten before use on every modeled path through the next statement | Only simple integer, boolean or character literals and bare identifier conditions. Calls, reads, compound assignments, loops, shadowing and unknown paths stop the proof. |
| RS-UNSAFE-REVIEW@1 | Security | Explicit unsafe block | Informational inventory for manual review. Does not evaluate invariants or classify a vulnerability. |
| RS-DEBUG-OUTPUT@1 | Security | An invocation spelled dbg!, std::dbg! or ::std::dbg! | Informational privacy review. Does not inspect secrets or prove disclosure. Shadowing and aliases affect coverage. |
| RS-MODULE-WIDTH@1 | Architecture | More than eight direct module declarations in one source file or declaration list | Low severity, high count confidence. Includes mutually exclusive configurations. Measures declaration count only. |

The architecture profile also computes a per-lockfile graph and counts cyclic components. The dependencies profile checks a limited [local advisory catalog](advisories.md). No secret extraction or source excerpts.

Fingerprints use masked file identity, rule and syntax bytes. Moving unchanged code down preserves identity. Editing its contents can change identity. Identical functions in the same file can share a fingerprint.

## shared quality checks

| ID | Languages | Evidence | Limits |
| --- | --- | --- | --- |
| FN-LENGTH@1 | C, C++, Go | Definition spans more than the configured lines | Includes blank lines. Go methods count. Rust retains RS-LENGTH@1. |
| FLOW-AFTER-RETURN@1 | Rust, C, C++, Go | A supported statement immediately follows a return or an if with two returning tails in one block | Local syntax only. Depth budget 16. Comments, external jumps, preprocessing, conditional compilation and macros can affect results. |

The mixed-language tests use 10 and 11 lines at a threshold of 10, malformed files and branching examples with one, both or neither alternative returning. Headers ending in .h use the C grammar. C++ headers use .hh, .hpp or .hxx. Other extensions outside the adapter list are counted separately. A successful parse does not imply security or architecture coverage. Those source profiles only cover Rust.

Evidence identifies the category, severity and basis. Syntax counts measure text, manual review marks an observation and local flow models a restricted set of edges. Confidence in an underlying defect is unknown in all three cases. The engine lacks type resolution and a complete control-flow graph. No numerical probability is assigned.
