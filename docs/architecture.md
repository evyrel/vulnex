# Execution model

React sends one of pick, remove or run to a Rust worker. A single job owns the snapshot slot. Cancellation uses a separate atomic flag. A channel carries processed file counts. The parser visits Rust syntax nodes iteratively. A transaction saves the summary and trims history. The UI receives metrics only.

The index considers up to 20,000 entries and 24 levels. It skips .git, target, vendor, node_modules, dist, generated and build directories. Limits are 512 KiB per file, 16 MiB per snapshot, 2,048 Rust files and 500 findings. Indexing and analysis have cooperative 30 and 60 second budgets. Blocking filesystem calls can outlast them. Capped traversal can select different subsets depending on filesystem order. Complete snapshots are sorted by file ID before parsing.
