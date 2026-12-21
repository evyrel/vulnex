![VULNEX](assets/wordmark.svg)

VULNEX is a local desktop code quality review tool by EVYREL Engineering. This private development build supports Rust folders and two syntax-based quality checks.

## Try it

Install [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), stable Rust with Clippy and rustfmt, and Node 24. From the repository root run

```sh
npm ci --ignore-scripts
npm run build
cargo run --locked -p vulnex
```

Choose English or Russian and a system, dark or light theme. Set the maximum function length to 10 in Settings. On Home choose **Add your project here → Folder**, select `tests/fixtures/positive`, then **Start audit → Open report**. The expected results are one 11-line function and one seven-parameter list. The negative fixture should produce no findings.

The snapshot stays in memory. Use Replace to read a changed folder again. Search by rule, file identifier or title, sort by line, and select a finding for details. History retains the latest 20 reports. Clear them in Settings.

## Scope

The app reads Rust files without building them. It masks paths and omits source excerpts. Partial results indicate skipped inputs, parse errors or limits. Review [rule coverage](docs/rule-coverage.md), [privacy](docs/privacy.md), [architecture](docs/architecture.md) and [verification status](docs/development-status.md) before use.

No archive or remote import, file watcher, history comparison, dependency analysis or security assessment is available. No installers are published. Platform support remains under validation.

## Checks

```sh
npm run lint
npm test
npm run build
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
```

See [development notes](docs/development.md), [contributions](CONTRIBUTING.md) and [security reporting](SECURITY.md). Project license pending owner approval. [Frontend notices](THIRD-PARTY-NOTICES.txt) cover bundled third-party UI code.
