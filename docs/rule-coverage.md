# Rule coverage

Only Rust quality checks run. Both report low severity and high confidence in the measured count. They make no claim about correctness. Files containing parse errors are excluded from the measurements.

| Tested rule | Condition | Limits |
| --- | --- | --- |
| RS-LENGTH@1 | A function definition spans more than the configured line count (default 80) | Counts comments and blank lines. Does not expand macros or resolve conditional compilation. |
| RS-PARAMS@1 | A function definition has more than six explicit parameter nodes | Excludes self receivers and variadics. Externally imposed signatures can be appropriate. |

No architecture, security, dependency, C, C++ or Go coverage. Zero findings only describes the measured subset. Fingerprints use masked file identity, rule and syntax bytes. Moving unchanged code down preserves identity. Editing its contents can change identity. Identical functions in the same file can share a fingerprint.
