# Changelog

## 1.2.5

- Added the MSVC `/Brepro` linker flag to the Windows build, so the PE timestamp and PDB GUID are derived from the build inputs instead of the build time. The Windows executable is now reproducible across CI runs, making the committed binary match the workflow artifacts.
- Rebuilt all committed binaries from the GitHub Actions build artifacts for 1.2.5.

## 1.2.4

- Beautify and Uglify now only change insignificant whitespace. They validate the text and then copy every original token in order, so duplicate object keys, integer-like key order, number literals (`1.0`, `1e3`, long decimals) and string escapes (including lone surrogates such as `\ud800`) are preserved exactly. Invalid JSON and values whose top level is not an object, array or null are still returned unchanged.
- Object parsing now uses a hash map for duplicate-key detection instead of scanning all earlier keys, keeping objects with many keys linear.
- Rebuilt the committed binaries from the GitHub Actions build artifacts instead of local builds, so the shipped executables can be traced back to a CI run.

## 1.2.3

- Restored the plugin ID to `yaohy2014.winc-json-tools` so it matches the plugin directory and bundled binary names. The repository remains `yaohy2014/winc-tools`, and the Registry registration file is `plugins/yaohy2014.winc-json-tools.toml`. Commands, settings, permissions, bundled binaries and plugin behaviour are unchanged.
- Bumped the version because release `v1.2.2` is already published and the release workflow refuses to overwrite it.

## 1.2.2

- Renamed the plugin ID from `yaohy2014.winc-json-tools` to `yaohy2014.winc-tools` to match the renamed repository `yaohy2014/winc-tools`. The Registry registration file is now `plugins/yaohy2014.winc-tools.toml`. Commands, settings, permissions, bundled binaries and plugin behaviour are unchanged.
- Bumped the version because release `v1.2.1` is already published and the release workflow refuses to overwrite it.

## 1.2.1

- The release workflow now also attaches standalone per-platform archives to the GitHub Release alongside the installable plugin ZIP: `winc-json-tools-windows-x64.zip`, `winc-json-tools-macos-x64.zip`, `winc-json-tools-macos-arm64.zip`, `winc-json-tools-linux-x64.zip` and `winc-json-tools-linux-arm64.zip`. Each contains the matching committed binary (`winc-json-tools.exe` on Windows, `winc-json-tools` on macOS and Linux). The plugin itself is unchanged, and the plugin ZIP remains the installable package that contains every binary.

## 1.2.0

- Added macOS and Linux support alongside Windows. The manifest now declares `platforms: ["macos", "linux", "windows"]`, and each command selects its executable per system: `bin/winc-json-tools.exe` on Windows and `bin/winc-json-tools-unix` on macOS and Linux.
- Bundled committed binaries for five system/architecture targets: Windows x64 (`winc-json-tools.exe`), macOS x64/arm64 and Linux x64/arm64 (static musl). `bin/winc-json-tools-unix` selects the matching binary at run time; Windows on ARM runs the x64 executable under x64 emulation.
- Added two process permissions, one for `bin/winc-json-tools.exe` and one for `bin/winc-json-tools-unix`.
- `.github/workflows/build.yml` now builds every supported target in a matrix (Windows x64, Linux x64/arm64, macOS x64/arm64), runs tests and committed-binary smoke checks where the target can run, and uploads the built binaries as workflow artifacts. The release job still packages the committed plugin files, now including every file under `bin/`, into the deterministic plugin ZIP and GitHub Release `v<version>`; the workflow still never commits or pushes binaries.
- Tests verify that every command target exists and that each committed binary has the expected format for its system and architecture.

## 1.1.0

- Restructured the repository for Winc Registry: the plugin now lives in `plugins/winc-json-tools/` with its own manifest, READMEs, LICENSE, CHANGELOG, AGENTS.md and locales. Development loading selects that directory; the repository root holds only the repository README, LICENSE, AGENTS.md and the build workflow.
- Added `.github/workflows/build.yml`: format, clippy and test checks, a Windows x64 build/test verification job, deterministic plugin ZIP packaging from the committed plugin files and a GitHub Release `v<version>`. The workflow refuses to overwrite an existing release, so the version must be bumped before shipping changes. It never commits or pushes binaries; rebuild and commit `bin/winc-json-tools.exe` locally (through a PR) when Rust sources change.
- License is MIT: the manifest, READMEs and both LICENSE files now declare MIT (the manifest and READMEs previously said `MIT` while the LICENSE file was Apache-2.0).
- Added root and plugin `AGENTS.md` notes covering the plugin ID and manifest rules, declarative-plugin constraints, build/verification commands and Registry publishing.
- Documented data handling in both READMEs: the executable only reads document/selection text from Winc on standard input and writes the result back on standard output.
- Added tests that keep the manifest, both locale sets, license, version and CHANGELOG consistent.

## 1.0.0

- First version.
- Port of the reference JSON helper operations: validate, beautify, uglify, escape and unescape.
- Document and selection commands for every operation.
- Big-number-preserving JSON parser and serializer.
- Rust implementation: self-contained Windows executable (source in `src/`), no Node.js or npm runtime dependency.
- Indentation setting with 2 spaces, 4 spaces or a tab.
- English and Simplified Chinese interface strings.
