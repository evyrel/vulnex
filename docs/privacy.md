# local data

The native picker passes the folder to Rust. The snapshot contains UTF-8 source text in process memory until replacement, removal or exit. No selected code is executed or edited. No runtime telemetry or remote analysis. Do not select a parent of the application's own data directory.

Reports include pseudonymous project, snapshot, file and occurrence IDs, code fingerprints, timestamps, revision, profile, coverage and diagnostic metadata. Hashes are pseudonyms and can be correlated across runs. The last 20 reports are kept locally in reports.sqlite in the application data directory. Clearing history is a logical deletion. Preferences live in local webview storage. Removing a snapshot leaves history intact.

Use local, stationary folders. The index skips symbolic links and special entries. On Unix it rejects files with multiple links and files on another device. Directory-relative reads use cap-std. Concurrent replacement, hard links, mount points, Windows reparse points and OS crash dumps have not been fully evaluated. No guarantee of complete confidentiality against local access.

Cargo snapshots now include manifest and lock text under the same memory limits. The report adds aggregate graph counts and, for a catalog match, a public crates.io package name, exact stable version and public advisory metadata. Paths, custom registry strings, raw dependency names outside the catalog, debug arguments and literals stay out of the report. No registry requests are made by the app.
