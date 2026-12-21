# offline advisory catalog

The bundled [data](../crates/quality/data/rustsec.json) is a limited projection of three RustSec records retrieved from OSV on 2026-12-21. Each record keeps a public package name, advisory ID, OSV modification timestamp and ordered pairs of introduced and fixed versions. The source advisories carry CC0-1.0. No descriptive text or exploit data is bundled.

| RustSec source | OSV record |
| --- | --- |
| [idna](https://rustsec.org/advisories/RUSTSEC-2024-0421.html) | [RUSTSEC-2024-0421](https://api.osv.dev/v1/vulns/RUSTSEC-2024-0421) |
| [regex](https://rustsec.org/advisories/RUSTSEC-2022-0013.html) | [RUSTSEC-2022-0013](https://api.osv.dev/v1/vulns/RUSTSEC-2022-0013) |
| [time](https://rustsec.org/advisories/RUSTSEC-2020-0071.html) | [RUSTSEC-2020-0071](https://api.osv.dev/v1/vulns/RUSTSEC-2020-0071) |

Only canonical crates.io registry entries with exact stable versions are compared. The matcher applies inclusive lower and exclusive upper bounds with SemVer precedence. An observed match is a prompt to check applicability. A fixed boundary is the end of that interval. It does not establish compatibility or that all later versions are unaffected.

All dependency reviews remain partial. Counts include package occurrences across separate locks. Unknown packages, path sources, Git, custom registries, prereleases and build metadata stay outside coverage. Cargo.toml requirements are never treated as installed versions. At most 64 matches enter a report. No background updates or automatic withdrawal handling. Refreshing this data requires a reviewed source change, a check for withdrawal, updated timestamps and boundary tests.

Catalog metadata comes from the local data file. The backend validates interval order and unique IDs once, reports the number of records and distinguishes unavailable data, partial catalog coverage and unsupported packages. Repeated matches from distinct lockfiles have different occurrence IDs.
