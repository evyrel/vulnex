# development

Start with [status](development-status.md). Use the root workspace and lockfiles. Build the frontend before compiling the window so Tauri can embed the assets. No development server is required. To regenerate icons run `npm run tauri -- icon assets/icon.svg`.

Run `cargo test -p quality synthetic -- --ignored --nocapture` for 200 generated files with 100 single-line function definitions each. Measure the test executable directly with /usr/bin/time -l on macOS to isolate peak process RSS from compiler memory. The fixture tests parsing throughput only.

For a native capture, launch the desktop build in a clean profile. Select English and Dark, set the line threshold to 10, choose tests/fixtures/positive and run the review. Check both measures, history, partial states and the light theme. Capture only the app window. Inspect pixels and metadata for private information before adding any image.

## Vitest lifecycle

The worker starts in the Node environment. A setup module then creates an isolated jsdom instance. This keeps DOM initialization outside the worker handshake. React components unmount after each test. The isolated worker retains its window reference until teardown to allow queued scheduler callbacks to finish. Tests do not retry failed assertions.

## native smoke test on macOS

Build the frontend, run a locked workspace build to populate the Cargo cache, then run `bash tests/native/macos.sh` from a logged-in desktop with Command Line Tools and Python 3. The script creates a temporary workspace with a unique identifier, an ephemeral WebKit store and a separate SQLite directory. It compiles an instrumented binary with the same frontend and backend. The temporary picker starts at the synthetic workspace and the worker rejects other selections. The normal desktop build contains no test driver.

The driver uses Cocoa to confirm the native folder panel and WebKit to operate the app controls. It checks the Cargo advisory and graph, selects the parse diagnostic, reopens a report, changes theme, clears the isolated history and verifies the empty state. It writes WebKit content snapshots to the printed temporary directory. No desktop recording or external windows are captured. Review images, remove metadata and check for personal information before committing. The temporary workspace can be removed after review.

The current driver runs 34 steps, including Analytics and a resize to 780 × 600. In the temporary test copy only, opaque CSS masks cover elements marked data-private before WebKit captures pixels. The native picker may need several confirmation attempts. A separate run must finish with an exit status of zero.
