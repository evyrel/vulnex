# desktop candidates

Use the manual run of [desktop checks](../.github/workflows/check.yml) on main. Ordinary pushes test and compile without producing installers. Packaging targets the following formats.

| runner | target | expected files |
| --- | --- | --- |
| windows-2025 | Windows x64 | MSI and NSIS executable |
| macos-15-intel | macOS Intel | DMG |
| macos-15 | macOS Apple Silicon | DMG |
| ubuntu-24.04 | Linux x64 | deb and AppImage |

The packaging job checks the host architecture, requires one file per format and checks that the Cargo and npm package versions agree. Candidates include a SHA-256 manifest, commit, changelog and license information. The workflow does not create a GitHub release. Uploads are restricted to private validation runs while [distribution checks](licensing.md) are outstanding.

Before publishing a version, reconcile notices against the actual artifacts. Test installation, launch, review, upgrade, history retention and removal on each matching operating system. Record tested OS versions, limitations and signing status in the notes. Verify the checksums after downloading. Do not disable operating system protections to run unsigned candidates.
