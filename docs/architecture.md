# Execution model

React sends one of pick, remove or run to a Rust worker. A single job owns the snapshot slot. Cancellation uses a separate atomic flag. A channel carries processed file counts. The parser visits Rust syntax nodes iteratively. A transaction saves the summary and trims history. The UI receives metrics only.

The index considers up to 20,000 entries and 24 levels. It skips .git, target, vendor, node_modules, dist, generated and build directories. Limits are 512 KiB per file, 16 MiB per snapshot, 2,048 Rust files and 500 findings. Indexing and analysis have cooperative 30 and 60 second budgets. Blocking filesystem calls can outlast them. Capped traversal can select different subsets depending on filesystem order. Complete snapshots are sorted by file ID before parsing.

## Cargo and category selection

A request carries four independent category flags. Rust files are visited for quality, architecture and security. The architecture and dependency profiles additionally read Cargo.toml and Cargo.lock from the same bounded snapshot. Graph and catalog results stay separate from source diagnostics. Older reports default to the quality profile.

The manifest reader counts normal, dev, build, workspace and target-specific declarations. It does not evaluate features, paths, replacements or patches. Each version 2–4 lock is processed independently with a maximum of 2,048 packages and 8,192 references. Duplicate package identities invalidate a lock. Name, name plus version and fully qualified references resolve only when unique. Unknown and ambiguous references are counted. Iterative Kosaraju traversal counts strongly connected components containing multiple packages or a self-loop. These are lockfile relationships and can include dev dependencies. They do not establish a runtime cycle.
