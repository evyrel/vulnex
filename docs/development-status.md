# Development status

Bootstrap on macOS 15.8.4 Intel. Onboarding, RU/EN settings, system/light/dark themes, local icons, navigation shell and CI configuration. TypeScript and Vite production build passed, Biome reported CSS selector ordering warnings. Native compilation pending. Home and History content follow in the local Rust milestone. No installers or verified screenshots.

## Rust quality library

Three tests passed with cargo test -p quality --locked on Intel macOS. Covered positive and negative inputs, masking, moved lines, syntax errors, binary and oversized files, excluded vendor content, cancellation, symlinks and snapshot isolation. Desktop integration pending.
