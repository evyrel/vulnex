# Local data

The native picker passes the folder to Rust. The snapshot contains UTF-8 Rust text in process memory until replacement, removal or exit. No selected code is executed or edited. No runtime telemetry or remote analysis. Do not select a parent of the application's own data directory.

Only opaque project and file IDs, code fingerprints, counts, rule IDs and positions enter reports. Hashes are pseudonyms and can be correlated across runs. The last 20 reports are kept locally in reports.sqlite in the application data directory. Clearing history is a logical deletion. Preferences live in local webview storage. Removing a snapshot leaves history intact.

Use local, stationary folders. Links and special entries are skipped. Directory-relative reads use cap-std. Concurrent replacement, hard links, mount points, Windows reparse points and OS crash dumps have not been fully evaluated. No guarantee of complete confidentiality against local access.
