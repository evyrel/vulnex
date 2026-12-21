![VULNEX](assets/wordmark.svg)

VULNEX is an offline desktop review tool by EVYREL Engineering. This private development build reads Rust source, Cargo manifests and lockfiles in a selected folder.

## What runs

- Six [Rust syntax checks](docs/rule-coverage.md) cover function size, arity, discarded parse results, module breadth, explicit unsafe blocks and debug output. Security observations require human review.
- A Cargo graph reports packages, unique edges, maximum outgoing degree, cyclic groups and ambiguous or missing references.
- The [offline catalog](docs/advisories.md) contains three published RustSec records for idna, regex and time. Dependency reviews always show partial coverage.
- English and Russian UI, system/light/dark themes, cancellation, search, sorting and local SQLite history.

## Try it

Install [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/), stable Rust with Clippy and rustfmt, and Node 24. From the repository root run

```sh
npm ci --ignore-scripts
npm run build
cargo run --locked -p vulnex
```

Choose a theme and language. On Home choose **Add your project here → Folder** and select `tests/fixtures/workspace`. Keep all categories enabled. Choose **Start audit → Open report**. The synthetic example should show two Rust observations, one resolved dependency edge and one advisory match. Open a finding or advisory for its details. Use History to reopen a report.

The snapshot stays in memory. Use Replace to read a changed folder again. History retains the latest 20 reports. Clear them in Settings.

## Scope

The application does not compile, execute, modify or upload selected code. It masks paths and omits source snippets. Catalog matches include public package and version metadata. No secret values are collected. No ZIP or GitHub input, file watcher, history comparison, online advisory updates or non-Rust grammars are available. A quiet report cannot establish security.

See [privacy](docs/privacy.md), [architecture](docs/architecture.md) and [verification status](docs/development-status.md). No installers are published.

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

See [development notes](docs/development.md), [contributions](CONTRIBUTING.md) and [security reporting](SECURITY.md). [Apache-2.0](LICENSE) for original code. See [licensing](docs/licensing.md). [Frontend notices](THIRD-PARTY-NOTICES.txt) cover bundled third-party UI code.
