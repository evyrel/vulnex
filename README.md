![VULNEX](assets/wordmark.svg)

Local desktop code quality review by EVYREL Engineering. Private development build. License pending owner approval.

See [development status](docs/development-status.md) and [design](docs/adr/001-desktop.md).

Install [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/), Rust stable and Node 24. Run `npm ci`, `npm run build`, then `cargo run --locked -p vulnex`. Run `npm run lint`, `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` before contributing.
