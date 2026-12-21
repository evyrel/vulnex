# Development status

## Verified code revision d1326d0

[Desktop checks](https://github.com/evyrel/vulnex/actions/runs/50700952840) passed on Windows 2025, Ubuntu 24.04, macOS 15 and macOS 15 Intel. Jobs run frontend lint, a component test with mocked IPC, production build, Rust formatting, strict Clippy, workspace tests and native compilation. These are build and test results only. No installer or full native interaction tests yet.

Local checks on macOS 15.8.4 Intel with Rust 1.100.1 and Node 24.24.0 included four passing Rust tests, Biome, typecheck, Vite production build and a native debug build. CoreGraphics confirmed a visible 1120 × 760 window in the initial smoke launch before the final report selection fix. Screen recording access was unavailable. See [development notes](development.md) for capture steps. Vitest workers timed out intermittently on this Mac, including on the last local retry. The revised test passed on all four CI runners. Vite warned about Lucide module directives. Clippy was verified in CI, and the redundant local run was stopped.

One unoptimized synthetic run on this Mac took 1.313 seconds to load and measure 200 files containing 20,000 lines. The test executable peaked at 4,333,568 bytes RSS according to /usr/bin/time -l. This measures repeated simple functions without a webview or database. It does not predict performance on a real workspace.

## Available

Bilingual onboarding, system/light/dark themes, local folder snapshots, background Rust quality review with cancellation, two syntax-based measurements, partial results, masked details, search, sorting, configurable line threshold and SQLite history. See [coverage](rule-coverage.md) and [privacy](privacy.md).

## Next checks and limits

Exercise native picker, cancellation, report selection, persistence across restarts and resize with a synthetic project on each OS. Verify platform icons, screen reader behavior and packaging. Review concurrent filesystem changes and Windows reparse points before accepting hostile inputs. The application is experimental.

No ZIP, GitHub input, drag and drop, watcher, history comparison, source viewer, other languages or other audit categories. No screenshots, installers, signed builds or releases. License and public visibility remain pending owner decisions.

## UI test environment

Moved jsdom initialization out of the worker handshake and added component cleanup. Two consecutive local runs have passed on the project volume. The test covers the renderer with mocked IPC. A separate native smoke check is required for the system picker and SQLite.

## Cargo and Rust review milestone

The previous scope description above applies to d1326d0. Current builds add four syntax checks, category selection, manifest parsing, per-lockfile graph summaries and limited offline matching. Dependency coverage is always partial. See rule-coverage.md and advisories.md for exact boundaries.

Biome and the production frontend build passed, with the existing Lucide directive warnings. Vitest passed three consecutive local runs on the project volume. An invalid SemVer test string was corrected to exercise the prerelease exclusion. Native UI and the final test matrix are being checked separately.

## Native asset check

[CI for 311acf0](https://github.com/evyrel/vulnex/actions/runs/50704634911) passed on all four runners. Eight local Rust checks passed in the quality crate. The new renderer test exercises an empty profile, dependency-only scope, partial coverage and advisory details. Both component tests passed together.

The first WebKit snapshot exposed missing brand images because the bundled SVG data URLs were outside the image policy. Vite now emits local image files. The first instrumented picker attempt terminated before confirmation and requires a repeat.
