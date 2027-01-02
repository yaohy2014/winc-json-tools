# Winc JSON Tools

A Winc plugin for JSON: validate, beautify, uglify, escape and unescape. It is a port of the reference JSON helper class (`isValid`, `escape`, `unescape`, `beautify`, `uglify`) to Winc plugin commands.

## Requirements

- Winc 0.4.0 or later, with the **Plugins** module enabled under Settings → Modules.
- Windows (x64), macOS (x64 or arm64, macOS 11 or later) or Linux (x64 or arm64). The plugin bundles self-contained executables for Windows x64, macOS x64/arm64 and Linux x64/arm64 and declares `platforms: ["macos", "linux", "windows"]`. Windows on ARM runs the x64 executable under x64 emulation. No Node.js or other runtime is needed.

## Install

Install from the Winc Registry (Winc >= 0.4.0) once this plugin is registered, or open **Settings → Plugins → Add Plugin** and choose the folder `plugins/winc-json-tools/` (or the packaged ZIP `winc-json-tools-1.2.5.zip`). Then turn the plugin on under **Installed** and approve its permission to run the bundled executable: `bin/winc-json-tools.exe` on Windows, or `bin/winc-json-tools-unix` on macOS and Linux.

To work on the source, use **Add Plugin → Load Development Plugin** and select `plugins/winc-json-tools/`. The repository root has no manifest or locale copy of its own.

## Commands

All commands are available from the command palette (search for `winc-json:` or `>` to list them) and from the editor when a document is active. Shortcuts can be assigned in **Settings → Shortcuts**. Winc also shows the plugin name as a dim label after each plugin command in the palette.

| Command | Input | Result |
| --- | --- | --- |
| winc-json: Validate | Whole document | Notification: valid JSON and its top-level type, or an error with line and column |
| winc-json: Beautify | Whole document | Replaces the document with indented JSON |
| winc-json: Uglify | Whole document | Replaces the document with compact JSON |
| winc-json: Escape | Whole document | Replaces the document with its escaped JSON string body |
| winc-json: Unescape | Whole document | Replaces the document with the unescaped string |
| winc-json: Validate Selection | Current selection | Same report for the selected text |
| winc-json: Beautify Selection | Current selection | Replaces the selection with indented JSON |
| winc-json: Uglify Selection | Current selection | Replaces the selection with compact JSON |
| winc-json: Escape Selection | Current selection | Replaces the selection with its escaped JSON string body |
| winc-json: Unescape Selection | Current selection | Replaces the selection with the unescaped string |

Selection commands need a non-empty selection. They replace the selection and keep the result selected, so you can chain commands such as Escape followed by Unescape. Document commands work in untitled tabs too.

## Behaviour

The transforms follow the reference helper:

- **Transforms only touch JSON objects, arrays and `null`.** This is the reference's `typeof JSON.parse(text) === "object"` check. Anything else — invalid JSON, or a valid top-level number, string or boolean — is returned unchanged and the command succeeds without changing the document. `winc-json: Validate` reports all valid JSON and adds a note when the top-level value is not an object, array or null, because the transforms will not change it.
- **Validate** reports syntax errors with a 1-based line and column. Whitespace and comments are not accepted; the grammar is strict RFC 8259.
- **Beautify** uses the indentation chosen in the plugin settings: 2 spaces, 4 spaces or a tab. It only changes insignificant whitespace: every original token is kept in its original order, so duplicate object keys are retained, integer-like keys are not reordered, and number literals and string escapes (including lone surrogates such as `\ud800`) stay exactly as written. Leading and trailing whitespace (including a final newline) is dropped.
- **Uglify** removes insignificant whitespace with the same token-preserving behaviour.
- **Escape** takes valid JSON text and returns the body of the equivalent JSON string literal, without the surrounding quotes. Quotes, backslashes, control characters and the extra characters escaped by `json-bigint` become escape sequences. Text that is not a JSON object, array or null is returned unchanged.
- **Unescape** adds `"` to either side when missing, parses the text as a JSON string and returns the string. If parsing fails, the text is returned unchanged.
- **Formatting never rewrites data.** `1.0`, `1e3`, `-0`, long decimal literals such as `9007199254740993` and escape sequences are emitted verbatim by Beautify and Uglify; only the whitespace between tokens changes. The reference implementation's `JSON.stringify`-style normalisation — merging duplicate keys, reordering integer-like keys, decoding escapes and rewriting number tokens — is intentionally not applied by these commands.
- **Invalid input is a no-op for transforms.** A transform command exits successfully with the original text; only `Validate` reports the problem with a notification.

### Differences from the reference

- The parser is strict RFC 8259. `json-bigint` accepted leading zeros such as `01`; this plugin rejects them as invalid JSON.
- A key named `__proto__` is kept as a regular data key. `json-bigint` rejects it by default.
- Beautify and Uglify are whitespace-only formatters: they preserve the input tokens and their order instead of applying `JSON.stringify`'s data normalisation.
- The helper is a single self-contained Rust executable built from the source in `src/`. It has no npm dependencies, and Node.js is not required.

## Settings

- **Indentation**: `2 spaces` (default), `4 spaces` or `Tab`. Used by the two Beautify commands.

## Permissions

The plugin starts only its own bundled executables, declared as a `process` permission for each command path:

- Windows: `bin/winc-json-tools.exe`, the x64 executable.
- macOS and Linux: `bin/winc-json-tools-unix`, a small launcher that runs the bundled `bin/winc-json-tools-macos-x64`, `bin/winc-json-tools-macos-arm64`, `bin/winc-json-tools-linux-x64` or `bin/winc-json-tools-linux-arm64` binary for the current system and architecture. The Linux binaries are static musl builds.

The program reads the document or selection from standard input and writes the result to standard output; it does not read or write project files, open network connections or run other programs. The launcher only starts the matching bundled binary.

## Data handling

- **Reads**: the document or selection text that Winc sends on standard input, and the `indent` choice from the plugin setting. The program does not open project files, environment state or network connections; the Unix launcher reads `uname` only to pick the bundled binary.
- **Stores**: nothing. The indentation choice is stored by Winc as a plugin setting; the executable keeps no files, caches or history.
- **Sends**: the transformed text on standard output (or the validation report on standard output/stderr) back to Winc. No data is sent to any external service.

## Files

This directory is the published plugin used by the Winc Registry; select it directly when loading the plugin for development.

```text
winc-json-tools/
├── plugin.json              # Published manifest: commands, settings, permission, platforms
├── bin/
│   ├── winc-json-tools.exe           # Windows x64 Rust executable
│   ├── winc-json-tools-unix          # macOS/Linux launcher: runs the matching binary below
│   ├── winc-json-tools-macos-x64     # macOS x64 executable
│   ├── winc-json-tools-macos-arm64   # macOS arm64 executable
│   ├── winc-json-tools-linux-x64     # Linux x64 static musl executable
│   └── winc-json-tools-linux-arm64   # Linux arm64 static musl executable
├── src/
│   ├── lib.rs               # JSON parser, serializer and operations
│   └── main.rs              # Command-line entry point
├── tests/
│   └── cli.rs               # Integration and manifest consistency tests
├── Cargo.toml               # Rust package definition (no dependencies)
├── Cargo.lock
├── .cargo/
│   └── config.toml          # Static CRT flags for the Windows x64 build
├── locales/
│   ├── en-US.json
│   └── zh-CN.json
├── README.md
├── README.zh-CN.md
├── CHANGELOG.md
├── LICENSE
└── AGENTS.md
```

Repository root files: `README.md`, `LICENSE`, `AGENTS.md` and `.github/workflows/build.yml`.

## Development

Requires a stable Rust toolchain (built with Rust 1.95, no external crates) and, for the plugin checks, Winc. Run from `plugins/winc-json-tools/`:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release --locked
winc plugin check .
winc plugin pack . -o ../../winc-json-tools-1.2.5.zip
```

`.github/workflows/build.yml` runs the same format, lint and test checks on pushes to `main`/`master` that touch the plugin, builds every supported target in a matrix (Windows x64, Linux x64/arm64 with static musl linking, macOS x64/arm64), tests the native targets, smoke-tests the committed binaries where they can run, and uploads the built binaries as workflow artifacts. It then packages the committed plugin files (including every file in `bin/`) into the plugin ZIP and publishes GitHub Release `v<version>` with that ZIP plus five platform archives (`winc-json-tools-windows-x64.zip`, `winc-json-tools-macos-x64.zip`, `winc-json-tools-macos-arm64.zip`, `winc-json-tools-linux-x64.zip`, `winc-json-tools-linux-arm64.zip`), each holding the matching committed binary. It fails when release `v<version>` already exists, so bump `version` in `plugin.json` and add a `CHANGELOG.md` section before shipping again. The workflow never commits binaries: the builds are not byte-reproducible and `main` requires pull requests. After changing Rust sources, rebuild the `bin/` files, either locally with the target toolchain or from the workflow's build artifacts, and commit them through a PR so the Registry source archive and the release ZIP carry the same executables. Tests verify that every command target exists and that each committed binary has the expected format for its system and architecture.

The tests include unit tests in `src/lib.rs` and integration tests in `tests/cli.rs`. The integration tests also check that the manifest, both locale sets, the license, the version and the CHANGELOG agree.

`.cargo/config.toml` adds `-C target-feature=+crt-static` for the Windows x64 build so the executable does not need the Visual C++ runtime DLLs. This is a declarative plugin, so it cannot declare `main.binaries`; the binaries are committed in `bin/` and every command names its executable with a per-system `command` object. The Unix launcher picks the architecture at run time because the manifest only selects by system, not by architecture.

To publish to [Winc Registry](https://github.com/DEEIX-AI/winc-registry), keep this directory at `plugins/winc-json-tools/`, keep the non-empty `LICENSE` and `README.md` inside it, and add a registration at `plugins/yaohy2014.winc-json-tools.toml` with the repository IDs, `path = "plugins/winc-json-tools"`, version `1.2.5` and the full commit SHA.

## License

MIT. See [LICENSE](LICENSE).
