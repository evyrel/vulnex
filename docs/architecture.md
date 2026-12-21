# execution model

React sends one of pick, remove, retry or run to a Rust worker. A single job owns the snapshot slot. Cancellation uses a separate atomic flag. A channel carries processed file counts. The parser visits syntax nodes for Rust, C, C++ and Go iteratively. A transaction saves the summary and trims history. The UI receives metrics only.

The index considers up to 20,000 entries and 24 levels. It skips .git, target, vendor, node_modules, dist, generated and build directories. Limits are 512 KiB per file, 16 MiB per snapshot, 2,048 files including Cargo metadata and 500 findings. Indexing and analysis have cooperative 30 and 60 second budgets. Blocking filesystem calls can outlast them. Entries are sorted before descent. A directory exceeding the remaining entry budget is rejected as a whole. Complete snapshots are sorted by file ID before parsing.

## Cargo and category selection

A request carries four independent category flags. Source files are visited for quality, architecture and security. The architecture and dependency profiles additionally read Cargo.toml and Cargo.lock from the same bounded snapshot. Graph and catalog results stay separate from source diagnostics. Older reports default to the quality profile.

The manifest reader counts normal, dev, build, workspace and target-specific declarations. It does not evaluate features, paths, replacements or patches. Each version 2–4 lock is processed independently with a maximum of 2,048 packages and 8,192 references. Duplicate package identities invalidate a lock. Name, name plus version and fully qualified references resolve only when unique. Unknown and ambiguous references are counted. Iterative Kosaraju traversal counts strongly connected components containing multiple packages or a self-loop. These are lockfile relationships and can include dev dependencies. They do not establish a runtime cycle.

## refresh and persistence

A run reopens entries through the selected directory handle. A change in size or modification time during a read excludes that file. Independent reads cannot provide a filesystem-wide atomic snapshot. The snapshot digest covers project identity and the admitted files. Occurrences use byte offsets to separate identical observations within a snapshot.

SQLite operations share a mutex. A transaction inserts a report up to 1 MiB and retains the last 20 rows. History loads five rows per request using the last ID as a cursor. An oversized or invalid entry returns an explicit page error. On write failure the worker retains one pending report. Retry uses that report without accepting a new payload from the webview. Removal or process exit discards it.

## language adapters and reports

The language adapter selects a tree-sitter grammar by extension. A worker reuses one parser, switches grammars as needed and visits clean trees in file ID order. Local return analysis joins both branches conservatively and stops at unknown constructs. See [coverage](rule-coverage.md). The backend sends evidence metadata, admitted and parsed counts by language, excluded file counts, catalog date and size, and separate occurrence IDs for each lockfile.

Analytics reads the retained history in batches under the storage mutex. Each summary belongs to one saved report. Selecting a project and timestamp displays counts for that single scan. The comparison uses the immediately preceding row for that project, even across page boundaries.

## local Rust binding analysis

For an eligible mutable declaration, the initial definition reaches the adjacent statement. A direct assignment of a scalar literal to the same binding replaces it. An absent else branch preserves the initial definition. If branches disagree the joined state becomes unknown. Only a definite replacement on all modeled paths emits a diagnostic. The evidence includes the declaration and the analyzed statement. The depth limit is 16 syntax nodes. This model does not propagate across arbitrary blocks or calls.

## comparing source observations

The scope ID covers the ordered opaque input IDs and input kinds. Contents may change. A different file set, threshold, profile or engine revision disables comparison. Both reports must be complete, fully parsed and free of limit or skip flags. Partial or cancelled scans interrupt the sequence. An older complete row is never substituted. Legacy reports without scope IDs cannot establish compatibility.

Counts are multiset intersections of source fingerprints. Moving code within a file can preserve its fingerprint. Changing syntax can turn one observation into an absent and an added observation. Absence on recheck does not prove remediation. The comparison excludes dependencies and never interprets a catalog change as a repair.
