# licensing review

The owner selected [Apache-2.0](../LICENSE) for original code and identified evyrel as the copyright holder. See [NOTICE](../NOTICE). The wordmark and icon are project SVG paths. The platform icons are generated from the icon. Screenshots depict the application with a synthetic project. System fonts are rendered by the OS. No font binaries are included. Neither the project name nor the logo implies endorsement of a fork.

## source distribution

The [inventory](dependencies.tsv) covers 425 external Cargo packages and 159 npm lock entries including target-specific and development dependencies. Run `python3 tools/licenses.py --check` after fetching the locked dependencies. The script verifies the inventory against package metadata. Changes to licenses and component provenance need human review. Dependencies are fetched separately. This tree includes no vendored dependency archives or installer payloads.

- MIT, ISC, BSD, Zlib, Blue Oak, Apache, Unicode, public domain and alternative grants occur in the dependency graph. Retain applicable notices with copies. Keep both grants where the expression uses AND, including brotli, dpi and unicode-ident. For r-efi use the MIT or Apache option. Keep the LLVM exception for target-lexicon and winx.
- cssparser, cssparser-macros, dtoa-short, option-ext, selectors and Lightning CSS packages declare MPL-2.0. Their files keep their original license. A binary distributor must identify included MPL components and tell recipients where to obtain the corresponding source. The inventory links to upstream archives. Include any modifications to covered files. See the [Mozilla FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/).
- libsqlite3-sys uses bundled [SQLite](https://www.sqlite.org/copyright.html). Tree-sitter and the Rust, C, C++ and Go grammars declare MIT. The language adapters and analysis rules live in this repository.
- [Notices](../THIRD-PARTY-NOTICES.txt) preserve frontend terms including the Feather portion of Lucide. The three [advisories](advisories.md) were checked against RustSec for explicit license exceptions and withdrawal. Recheck on each update.

## binary distribution

The source inventory alone cannot certify an installer. Before distributing binaries, reconcile actual linked and embedded components, platform runtimes and toolchain notices for each target. Include required notices and corresponding source access with each artifact. Some upstream packages declare terms only in metadata. Obtain missing texts from the exact upstream revisions before bundling those components.
