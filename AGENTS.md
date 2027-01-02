# AGENTS.md

Winc Registry plugin repository. The plugin lives in `plugins/winc-json-tools/` — see [`plugins/winc-json-tools/AGENTS.md`](plugins/winc-json-tools/AGENTS.md) for command behaviour, CLI details and verification commands.

## Layout

- `plugins/winc-json-tools/plugin.json` — the only plugin manifest and the source of truth for commands, settings, permissions, license, READMEs, `CHANGELOG.md`, `LICENSE` and `locales/`.
- Repository root — [`.github/workflows/build.yml`](.github/workflows/build.yml), `README.md`, `LICENSE` and this file. There is no root manifest or root locale copy; load the plugin for development by selecting `plugins/winc-json-tools/` in **Add Plugin → Load Development Plugin**.

## Plugin ID

`id` is `yaohy2014.winc-json-tools`: Winc's globally unique plugin identifier, two dot-separated lowercase segments of the form `<publisher>.<name>` (`winc.*` is reserved for official plugins). It is the identity the Winc Registry indexes; the registration file is named `plugins/<id>.toml`. Once registered, an ID cannot be reassigned. Renaming it is a breaking identity change: update the manifest, the registration filename and every ID reference in the READMEs, `AGENTS.md` and root `README.md` together.

`tests/cli.rs` asserts that the manifest version appears in `CHANGELOG.md` and the READMEs, that the declared license matches the LICENSE text and the repository `LICENSE`, and that locale keys referenced by the manifest exist in both `locales/en-US.json` and `locales/zh-CN.json`.

## Plugin type constraint

This is a **declarative** plugin (`type: "declarative"`): the schema forbids `main` and therefore `main.binaries`. Winc installs a declarative plugin from the pinned source archive directory, so the executables must be committed under `plugins/winc-json-tools/bin/`: `winc-json-tools.exe` (Windows x64) and the macOS/Linux binaries selected through the `winc-json-tools-unix` launcher. Do not try to move them to a GitHub Release or add `main.binaries`; that is only for code plugins. The release workflow still publishes a plugin ZIP for manual installs.

## Build workflow

`.github/workflows/build.yml` runs on pushes to `main`/`master` touching `plugins/winc-json-tools/**` or the workflow file, and on `workflow_dispatch`:
- `check` (ubuntu): `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, and a guard that fails when release `v<version>` already exists.
- `build` (matrix): Windows x64 on `windows-latest`, Linux x64/arm64 on `ubuntu-latest` (static musl via `rust-lld`), and macOS x64/arm64 on `macos-latest`; each job runs `cargo build --release --locked --target <triple>`, host `cargo test --locked`, a smoke test of the committed binary where the target can run, and uploads the built binary as a workflow artifact.
- `release` (ubuntu, only for refs `main`/`master`): writes the deterministic plugin ZIP `winc-json-tools-<version>.zip` from the committed plugin files (including all six files under `bin/`), creates the five platform archives `winc-json-tools-{windows-x64,macos-x64,macos-arm64,linux-x64,linux-arm64}.zip` from the same committed binaries, and creates GitHub Release `v<version>` with all six assets. A `workflow_dispatch` on another branch builds and uploads artifacts without publishing a release.

The workflow never commits or pushes binaries. The builds are not byte-reproducible (and Windows MSVC only targets x64), and `main` requires changes through pull requests, so an Actions push is rejected. When Rust sources change, rebuild all six files under `plugins/winc-json-tools/bin/` — locally for each target (`x86_64-pc-windows-msvc`, `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`, `x86_64-apple-darwin`, `aarch64-apple-darwin`) or from the workflow's build artifacts — and include them in the PR. Prefer the workflow artifacts: dispatch `build.yml` on a non-main branch, download that run's artifacts, commit them, and link the run so the hashes can be compared. Those committed files are what both the Registry source archive and the release ZIP install. Keep the Unix script and binaries executable (git mode `100755`); never add a file named `bin/winc-json-tools` without an extension, because on Windows it collides with `bin/winc-json-tools.exe`.

Never overwrite a published release or a registered version: bump `version` in `plugins/winc-json-tools/plugin.json`, add a `CHANGELOG.md` section and update the version references in the plugin READMEs and this repository's root README.

## Local checks

From `plugins/winc-json-tools/`: `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `cargo build --release --locked`. `winc plugin check .` validates the manifest and `winc plugin pack .` builds the installable ZIP (Winc's CLI is on Windows; CI does not run it). Also validate the manifest against `https://winc.si/schema/plugin.schema.json` if Winc is unavailable.

## Registry publishing

Push to the default branch, copy the full commit SHA, and open a PR to `DEEIX-AI/winc-registry` adding `plugins/yaohy2014.winc-json-tools.toml` with `repository`, `owner_id`, `repository_id`, `path = "plugins/winc-json-tools"`, `version` and `commit` (and `[[authors]]`). The plugin READMEs must disclose what the program reads, stores and sends; keep them accurate when behaviour changes.
