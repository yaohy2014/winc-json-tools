# Winc JSON Tools plugin

Repository for the `yaohy2014.winc-json-tools` Winc declarative plugin. The plugin lives in [`plugins/winc-json-tools/`](plugins/winc-json-tools/) and provides validate, beautify, uglify, escape and unescape commands for JSON documents and selections on Windows, macOS and Linux.

- Plugin documentation: [`plugins/winc-json-tools/README.md`](plugins/winc-json-tools/README.md) (中文: [`README.zh-CN.md`](plugins/winc-json-tools/README.zh-CN.md))
- Manifest: [`plugins/winc-json-tools/plugin.json`](plugins/winc-json-tools/plugin.json) — the single manifest; `yaohy2014.winc-json-tools` is the plugin ID registered with Winc (two dot-separated segments, `<publisher>.<name>`).
- Build workflow: [`.github/workflows/build.yml`](.github/workflows/build.yml) checks formatting, clippy and tests on Linux, builds every supported target in a matrix (Windows x64, Linux x64/arm64, macOS x64/arm64), smoke-tests the committed binaries where they can run, uploads the built binaries as workflow artifacts, packages the committed plugin files (including every file in `bin/`) into the plugin ZIP, and publishes GitHub Release `v<version>` with the plugin ZIP and five platform archives (`winc-json-tools-windows-x64.zip`, `winc-json-tools-macos-x64.zip`, `winc-json-tools-macos-arm64.zip`, `winc-json-tools-linux-x64.zip`, `winc-json-tools-linux-arm64.zip`), each holding the matching committed binary. It fails when `v<version>` already exists, so a published release is never overwritten.
- Binary updates: the workflow never commits or pushes binaries (`main` requires pull requests, and the builds are not byte-reproducible). After changing Rust sources, rebuild the files in `plugins/winc-json-tools/bin/` locally for each target or download them from the workflow run's build artifacts, then commit them through a PR. `bin/winc-json-tools-unix` is the macOS/Linux launcher that selects `winc-json-tools-macos-x64`, `winc-json-tools-macos-arm64`, `winc-json-tools-linux-x64` or `winc-json-tools-linux-arm64`.
- Development loading: use **Add Plugin → Load Development Plugin** and select `plugins/winc-json-tools/`. There is no root-level manifest or locale copy.
- Registry registration: add `plugins/yaohy2014.winc-json-tools.toml` to [DEEIX-AI/winc-registry](https://github.com/DEEIX-AI/winc-registry) with this repository's owner/repository IDs, path `plugins/winc-json-tools`, version `1.2.5` and the full commit SHA. Declarative plugins are installed from the pinned source archive, so the release is for people who want the ZIP, not a Registry requirement.
- Change notes: [CHANGES.md](CHANGES.md) — 本次改动的中文说明。

## License

MIT. See [LICENSE](LICENSE).
