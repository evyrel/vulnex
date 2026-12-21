# development status

## historical desktop milestone

The earlier version ran six Rust syntax checks and read Cargo manifests and lockfiles. The four categories are independently selectable. See [coverage](rule-coverage.md), [the three-record catalog](advisories.md), [privacy](privacy.md) and [the execution model](architecture.md). Security entries are manual review observations. Dependency reviews are always partial.

[Desktop checks for 2ef78d2](https://github.com/evyrel/vulnex/actions/runs/50705567248) passed on Windows 2025, Ubuntu 24.04, macOS 15 and macOS 15 Intel. Each job ran the component tests, Biome, TypeScript and Vite, Rust formatting, strict Clippy, workspace tests and a native build. This matrix establishes build and test results only.

Locally on macOS 15.8.4 Intel with Rust 1.100.1 and Node 24.24.0, eight quality crate tests passed. After moving jsdom setup out of the Vitest worker handshake the original suite passed three consecutive times. Both renderer tests then passed together, including category selection and advisory details. They use mocked IPC. The production frontend build passed with the existing Lucide directive warnings. The debug app launched in a 1120 × 760 window.

The initial screenshots exposed blocked inline image URLs. Vite now emits local SVG files. WebKit captures confirmed that the brand renders without weakening the content policy.

## previous limits

Exercise cancellation, persistence across restarts, resize and screen readers across platforms. Review filesystem races, mount points and Windows reparse behavior. There is no ZIP, GitHub input, watcher, history comparison, source viewer, online advisory update, non-Rust grammar, signed build, installer or release. The owner subsequently approved Apache-2.0.

## historical measurement

At d1326d0 a synthetic run on Intel macOS took 1.313 seconds to load and measure 200 files containing 20,000 lines. The test executable peaked at 4,333,568 bytes RSS. That benchmark used two checks and excluded the webview and database. It does not represent the new profiles.

## native verification

An instrumented Intel macOS build completed all 24 steps of tests/native/macos.sh. It used the system folder picker with the synthetic workspace, the Rust worker, the limited catalog and isolated SQLite storage. The report showed three parsed files, two Rust observations, one resolved edge and one matching advisory. Reopening the report and deleting history worked. A separate read-only query found zero remaining rows. The first driver crashed while confirming the panel and the second stalled before selecting the report. Deferring panel confirmation and scheduling webview clicks separately allowed the flow to finish.

Screen inspection prompted a sticky sidebar, a scroll reset on navigation and explicit separation of graph counters. Biome, TypeScript, production frontend build and both component tests passed after layout changes.

## v2 baseline and order of work

At f8c11a0 the [four CI jobs](https://github.com/evyrel/vulnex/actions/runs/50707677843) passed. Inspection confirmed stale snapshot reuse on repeat scans, omission of history rows above a character cutoff, discard of results after a storage error, file fingerprints shared across projects and silent exclusion of non-Rust inputs. Existing rules are six Rust syntax checks with a three-record catalog. No evidence of a complete semantic engine.

First address reload, identity, coverage, cancellation and persistence. Then extend language adapters and bounded control-flow analysis. Verify with synthetic projects before any visual redesign or distribution work. The owner selected Apache-2.0. Publication remains subject to the history, assets, dependency and CI checks.

## four-language verification

The [snapshot and persistence checks](https://github.com/evyrel/vulnex/actions/runs/50833532727) passed across the four CI runners. The next iteration adds C, C++ and Go parsing, local return analysis, per-lock matches, per-report analytics and nine masked WebKit captures. On Intel macOS, 17 Rust tests and three renderer tests passed. The separate debug benchmark processed 200 files with 20,000 single-line functions in 2.656 seconds in one run. This includes snapshot creation and parsing. It excludes SQLite and the window. Different machine load and rule sets preclude a direct speed comparison.

Remaining work includes symbol resolution, richer flow analysis, per-file coverage, external data updates, redesigned navigation and tested installers. No stable release is available.

## binding flow and desktop packaging

Added a Rust binding analysis for scalar initializers and a separate branch-join regression test. The renderer suite now has five tests including history pagination and analytics isolation. The Intel macOS native run at the preceding UI milestone completed 34 steps with the real system picker, an isolated SQLite store and masked screenshots. A read-only check after deletion returned zero rows. The picker required repeated confirmations. The previous 24-step results above are historical.

See [candidate packaging](distribution.md) for the manual workflow. An automated build alone does not verify installation or authorize a stable release.

## comparison verification

The current local suite passed 20 Rust tests plus five UI tests. Tests cover different projects, duplicate observations, profile and revision mismatch, invalid syntax, renamed inputs and an incompatible report between two completed reports. The comparison covers source observations only. The default dependency review remains partial with the bundled catalog, so use a complete source-only profile to compare compatible reports. No missing observation is treated as proof of a repair.

The [manual packaging run](https://github.com/evyrel/vulnex/actions/runs/50836989603) targets 24cf49f, before the comparison change. The Apple Silicon DMG passed SHA-256 and disk image verification. This does not establish installation or runtime behavior.
