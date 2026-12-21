# Development

Start with [status](development-status.md). Use the root workspace and lockfiles. Build the frontend before compiling the window so Tauri can embed the assets. No development server is required. To regenerate icons run `npm run tauri -- icon assets/icon.svg`.

Run `cargo test -p quality synthetic -- --ignored --nocapture` for 200 generated files with 100 single-line function definitions each. Measure the test executable directly with /usr/bin/time -l on macOS to isolate peak process RSS from compiler memory. The fixture tests parsing throughput only.

For a native capture, launch the desktop build in a clean profile. Select English and Dark, set the line threshold to 10, choose tests/fixtures/positive and run the review. Check both measures, history, partial states and the light theme. Capture only the app window. Inspect pixels and metadata for private information before adding any image.

## Vitest lifecycle

The worker starts in the Node environment. A setup module then creates an isolated jsdom instance. This keeps DOM initialization outside the worker handshake. React components unmount after each test. The isolated worker retains its window reference until teardown to allow queued scheduler callbacks to finish. Tests do not retry failed assertions.
