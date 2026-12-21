# Development status

Bootstrap on macOS 15.8.4 Intel. Onboarding, RU/EN settings, system/light/dark themes, local icons, navigation shell and CI configuration. TypeScript and Vite production build passed, Biome reported CSS selector ordering warnings. Native compilation pending. Home and History content follow in the local Rust milestone. No installers or verified screenshots.

## Rust quality library

Three tests passed with cargo test -p quality --locked on Intel macOS. Covered positive and negative inputs, masking, moved lines, syntax errors, binary and oversized files, excluded vendor content, cancellation, symlinks and snapshot isolation. Desktop integration pending.

## Desktop integration

Added native folder selection, background jobs, cancellation, file counters, report details, settings and SQLite history. Frontend production compilation passed after correcting the type for byte offsets. Added a mocked IPC component test and storage test. Verification in progress. macOS screen recording permission is unavailable. See development.md for capture steps.

Remaining gaps include native end-to-end testing, archive and remote inputs, watcher, drag and drop, snapshot comparison, additional languages and categories, source navigation, packaging, licensing and release verification. Treat local input as experimental.

## Native launch and report selection

The workspace built on macOS 15.8.4 Intel with Rust 1.100.1 and Node 24.24.0. A smoke launch created a visible 1120 × 760 window, verified by process ID through CoreGraphics. No screenshot or full native interaction test. Production Vite build passed with two Lucide module directive warnings. Biome lint passed. A clean copy passed the component test after worker timeouts on the project volume. Intel CI intermittently failed to find the report details. Separated navigation resets from job completion and made the test wait for the details view.
