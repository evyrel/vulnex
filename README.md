<img src="assets/wordmark.svg" alt="VULNEX" width="240">

VULNEX is a desktop application from EVYREL Engineering for local source review and Cargo dependency analysis.

**english** · [русский](README.ru.md)

![review of a synthetic Rust workspace with identifiers masked](docs/screenshots/report.png)

## overview

Choose a folder, select review categories and inspect a report without building the selected project. The report distinguishes syntax observations, local control flow, measurements and published dependency advisories. [More screenshots](docs/screenshots)

## features

- Select quality, security, architecture and dependency checks independently.
- Inspect line ranges, sort and search findings, and review Cargo graph counts.
- Reopen the latest 20 local reports and inspect analytics by project and audit. Compare source findings with the immediately preceding compatible run. An incompatible predecessor blocks comparison.
- Switch between English and Russian and follow the system, light or dark theme.

## supported languages

| input | coverage |
| --- | --- |
| Rust | function length, parameter count, module breadth, discarded parse results, manual unsafe and debug reviews, overwritten initial values and local flow |
| C, C++, Go | syntax parsing, function length and local return paths |
| Cargo | manifest declarations, lockfile graphs and limited advisory matching |

## installation

Build from source for now. No tested installer is published. The [CI matrix](.github/workflows/check.yml) targets Windows x64, Linux x64 and macOS on Intel and Apple Silicon. The native interaction test runs on Intel macOS.

## build from source

Install [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), stable Rust and Node.js 24. From the repository root run

```sh
npm ci --ignore-scripts
npm run build
cargo run --locked -p vulnex
```

## usage

Choose **Home → Add your project here → Folder** and select `tests/fixtures/workspace`. Keep all categories enabled and choose **Start audit → Open report**. Expect two Rust observations, one dependency edge and one RustSec match. Each start rereads the directory. Use **History** to reopen a report and **Settings** to clear saved reports.

## architecture

React communicates with a Tauri worker. Rust owns directory access, immutable audit snapshots, analysis and SQLite storage. A failed write leaves the report in memory for retry until removal or exit. [Execution model](docs/architecture.md)

## analysis engine

Tree-sitter provides syntax trees. The Rust engine applies local rules, joins supported branches and computes strongly connected components per lockfile. A [three-record catalog](docs/advisories.md) covers selected versions of idna, regex and time. Consult the [coverage table](docs/rule-coverage.md) for evidence and exclusions.

## privacy

Review runs locally. The app does not execute, modify or upload selected code. History contains pseudonymous IDs, metrics, locations and matched public package metadata. Local storage is unencrypted. [Data handling](docs/privacy.md)

## testing

Run `npm run lint`, `npm test`, `npm run build`, `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked`. The 34-step macOS test exercised the picker, a real audit, analytics, resizing, themes and history deletion. [Test results](docs/development-status.md) · [Native test instructions](docs/development.md)

## limitations

A clean report cannot establish safety. There is no complete type, macro or interprocedural analysis. Files with syntax errors are excluded from rules. Resource limits and catalog gaps can yield partial results. Use a stationary local directory.

## roadmap

Extend symbol resolution and data flow, validate offline catalog updates and verify [platform installers](docs/distribution.md).

## contributing

Read the [contribution guide](CONTRIBUTING.md) and [security policy](SECURITY.md). Use synthetic projects for tests.

## license

Original code © 2026 evyrel, [Apache-2.0](LICENSE). See [NOTICE](NOTICE), [third-party terms](THIRD-PARTY-NOTICES.txt) and the [license review](docs/licensing.md). Forks may not claim official EVYREL Engineering endorsement.
