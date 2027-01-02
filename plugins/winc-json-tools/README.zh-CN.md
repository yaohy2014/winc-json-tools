# Winc JSON 工具

Winc JSON 工具是一个 Winc 的 JSON 插件：校验、美化、压缩、转义和反转义。它是参考 JSON 助手类（`isValid`、`escape`、`unescape`、`beautify`、`uglify`）在 Winc 插件命令中的移植。

## 要求

- Winc 0.4.0 或更高版本，并在 设置 → 模块 中启用 **插件** 模块。
- Windows（x64）、macOS（x64 或 arm64，macOS 11 或更高版本）或 Linux（x64 或 arm64）。插件随包提供 Windows x64、macOS x64/arm64 和 Linux x64/arm64 的自包含可执行文件，清单声明了 `platforms: ["macos", "linux", "windows"]`。Windows on ARM 通过 x64 模拟运行 x64 可执行文件。不需要 Node.js 或其他运行时。

## 安装

完成 Registry 登记后，可从 Winc Registry 安装（需要 Winc >= 0.4.0）；也可以打开 **设置 → 插件 → 添加插件**，选择 `plugins/winc-json-tools/` 文件夹或打包好的 ZIP（`winc-json-tools-1.2.3.zip`）。然后在 **已安装** 中开启插件，并批准它运行插件自带可执行文件的权限：Windows 上是 `bin/winc-json-tools.exe`，macOS 和 Linux 上是 `bin/winc-json-tools-unix`。

如果要修改源码进行开发，使用 **添加插件 → 加载开发插件**，选择 `plugins/winc-json-tools/`。仓库根目录没有自己的清单或界面文本副本。

## 命令

所有命令都可以在命令面板中搜索 `winc-json:`（或输入 `>` 查看全部命令）找到，并在有活动文档时使用。可以在 **设置 → 快捷键** 中为它们设置快捷键。Winc 会在命令面板中每条插件命令后面以浅色显示插件名。

| 命令 | 输入 | 结果 |
| --- | --- | --- |
| winc-json: 校验 | 整篇文档 | 通知：JSON 有效及顶层类型，或带行列号的错误 |
| winc-json: 美化 | 整篇文档 | 用带缩进的 JSON 替换文档 |
| winc-json: 压缩 | 整篇文档 | 用紧凑的 JSON 替换文档 |
| winc-json: 转义 | 整篇文档 | 用其转义后的 JSON 字符串主体替换文档 |
| winc-json: 反转义 | 整篇文档 | 用反转义后的字符串替换文档 |
| winc-json: 校验选区 | 当前选区 | 对所选文本给出同样的校验报告 |
| winc-json: 美化选区 | 当前选区 | 用带缩进的 JSON 替换选区 |
| winc-json: 压缩选区 | 当前选区 | 用紧凑的 JSON 替换选区 |
| winc-json: 转义选区 | 当前选区 | 用其转义后的 JSON 字符串主体替换选区 |
| winc-json: 反转义选区 | 当前选区 | 用反转义后的字符串替换选区 |

选区命令需要非空选区。它们会替换选区并保持结果处于选中状态，因此可以连续执行「转义」再「反转义」。文档命令在未保存的新标签页中也可用。

## 行为

转换遵循参考代码：

- **只处理顶层为 JSON 对象、数组或 `null` 的文本。** 对应参考代码中的 `typeof JSON.parse(text) === "object"` 判断。其他文本（无效 JSON，或顶层为数字、字符串、布尔的合法 JSON）会原样返回，命令正常结束且不修改文档。`winc-json: 校验` 会报告所有合法 JSON，并在顶层不是对象、数组或 `null` 时给出提示，因为转换命令不会改变这类内容。
- **校验** 会以从 1 开始的行号和列号报告语法错误。不接受注释和多余逗号；语法为严格的 RFC 8259。
- **美化** 使用插件设置中选择的缩进：2 个空格、4 个空格或制表符。结果与 `JSON.stringify(value, null, space)` 相同。和 `JSON.stringify` 一样，原文本首尾的空白（包括结尾换行）会被去掉。
- **压缩** 的结果与不带缩进的 `JSON.stringify(value)` 相同。
- **转义** 接收合法的 JSON 文本，返回对应 JSON 字符串字面量的主体（不含两侧引号）。引号、反斜杠、控制字符以及 `json-bigint` 额外转义的字符会变成转义序列。不是 JSON 对象、数组或 `null` 的文本原样返回。
- **反转义** 在两侧缺少 `"` 时补上，然后把文本解析为 JSON 字符串并返回字符串内容。解析失败时原样返回。
- **大数保持完整精度。** 长度超过 15 个字符的数字字面量按精确小数保留，与 `json-bigint` 类似，因此 `{"id": 9007199254740993}` 不会被舍入成 `9007199254740992`。整数形式的键仍遵循 JavaScript 对象的键顺序；量级达到 `1e21` 或不大于 `1e-6` 的值会以科学计数法输出（`1.2345678901234567890123456789e+29`），与 `json-bigint` 的数字格式一致。普通数字遵循 `JSON.stringify`：`1.0` 变成 `1`，`1e3` 变成 `1000`，`-0` 变成 `0`。
- **无效输入对转换命令是无操作。** 转换命令会以原始文本成功结束；只有 `校验` 会用通知报告问题。

### 与参考代码的差异

- 解析器严格遵循 RFC 8259。`json-bigint` 接受 `01` 这样的前导零；本插件将其视为无效 JSON。
- 名为 `__proto__` 的键会作为普通数据键保留；`json-bigint` 默认拒绝它。
- 助手是自包含的 Rust 可执行文件，源码位于本目录的 `src/`。不需要 npm 依赖，也不再需要 Node.js。

## 设置

- **缩进**：`2 个空格`（默认）、`4 个空格` 或 `制表符`，供两条美化命令使用。

## 权限

插件只启动自带的以下可执行文件，每条命令路径都声明为 `process` 权限：

- Windows：`bin/winc-json-tools.exe`，即 x64 可执行文件。
- macOS 和 Linux：`bin/winc-json-tools-unix`，一个很小的启动脚本，按当前系统和架构运行插件自带的 `bin/winc-json-tools-macos-x64`、`bin/winc-json-tools-macos-arm64`、`bin/winc-json-tools-linux-x64` 或 `bin/winc-json-tools-linux-arm64`。Linux 二进制是静态 musl 构建。

程序从标准输入读取文档或选区，把结果写到标准输出；不读写项目文件、不访问网络，也不运行其他程序。启动脚本只负责运行对应的自带二进制。

## 数据处理

- **读取**：Winc 通过标准输入发送的文档或选区文本，以及插件设置中的 `indent` 缩进选项。程序不打开项目文件、不读取其他环境状态，也不建立网络连接；Unix 启动脚本只调用 `uname` 来选择自带的二进制。
- **保存**：不保存任何内容。缩进选项由 Winc 作为插件设置保存；可执行文件不写文件、缓存或历史记录。
- **发送**：把转换后的文本写到标准输出（校验报告写到标准输出或标准错误），交回 Winc。不向任何外部服务发送数据。

## 文件

本目录是发布到 Winc Registry 的插件目录；开发加载时直接选择本目录。

```text
winc-json-tools/
├── plugin.json              # 发布清单：命令、设置、权限、平台
├── bin/
│   ├── winc-json-tools.exe           # Windows x64 的 Rust 可执行文件
│   ├── winc-json-tools-unix          # macOS/Linux 启动脚本：运行下面匹配架构的二进制
│   ├── winc-json-tools-macos-x64     # macOS x64 可执行文件
│   ├── winc-json-tools-macos-arm64   # macOS arm64 可执行文件
│   ├── winc-json-tools-linux-x64     # Linux x64 静态 musl 可执行文件
│   └── winc-json-tools-linux-arm64   # Linux arm64 静态 musl 可执行文件
├── src/
│   ├── lib.rs               # JSON 解析器、序列化和操作
│   └── main.rs              # 命令行入口
├── tests/
│   └── cli.rs               # 集成与清单一致性测试
├── Cargo.toml               # Rust 包定义（无外部依赖）
├── Cargo.lock
├── .cargo/
│   └── config.toml          # Windows x64 静态 CRT 编译参数
├── locales/
│   ├── en-US.json
│   └── zh-CN.json
├── README.md
├── README.zh-CN.md
├── CHANGELOG.md
├── LICENSE
└── AGENTS.md
```

仓库根目录文件：`README.md`、`LICENSE`、`AGENTS.md` 和 `.github/workflows/build.yml`。

## 开发

需要稳定版 Rust 工具链（使用 Rust 1.95 构建，无外部 crate）；`winc plugin check` 和 `winc plugin pack` 需要 Winc。在 `plugins/winc-json-tools/` 中运行：

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release --locked
winc plugin check .
winc plugin pack . -o ../../winc-json-tools-1.2.3.zip
```

`.github/workflows/build.yml` 会在推送到 `main`/`master` 且改动涉及插件时运行同样的格式、检查和测试，并通过构建矩阵编译所有支持的平台（Windows x64、使用静态 musl 链接的 Linux x64/arm64、macOS x64/arm64），在原生平台运行测试和已提交二进制的冒烟检查，并把构建出的二进制作为工作流附件上传。随后用仓库里已提交的插件文件（包括 `bin/` 中的全部文件）打包插件 ZIP，并发布 GitHub Release `v<version>`，同时附上五个平台压缩包（`winc-json-tools-windows-x64.zip`、`winc-json-tools-macos-x64.zip`、`winc-json-tools-macos-arm64.zip`、`winc-json-tools-linux-x64.zip`、`winc-json-tools-linux-arm64.zip`），每个包里是对应的已提交二进制。如果 `v<version>` 发布已经存在，工作流会失败，因此再次发布前需要提升 `plugin.json` 的 `version` 并更新 `CHANGELOG.md`。工作流不提交二进制：构建不是逐字节可复现的，而且 `main` 只接受 PR。改动 Rust 源码后，请在本地用对应目标工具链重新构建 `bin/` 里的文件，或从工作流的构建附件下载，然后随 PR 提交，这样 Registry 源码归档和发布 ZIP 里是同样的可执行文件。测试会检查每条命令的目标文件是否存在，以及每个已提交二进制是否符合对应系统和架构的格式。

测试包括 `src/lib.rs` 中的单元测试和 `tests/cli.rs` 中的集成测试；集成测试还会检查清单、两套界面文本、许可证、版本号与更新日志彼此一致。

`.cargo/config.toml` 为 Windows x64 构建添加了 `-C target-feature=+crt-static`，因此可执行文件不依赖 Visual C++ 运行库 DLL。本插件是声明式插件，不能声明 `main.binaries`；二进制直接提交在 `bin/` 里，每条命令用按系统分键的 `command` 对象指定可执行文件。因为清单只按系统、不按架构选择，Unix 启动脚本在运行时挑选对应的架构二进制。

要发布到 [Winc Registry](https://github.com/DEEIX-AI/winc-registry)，请保持本目录位于 `plugins/winc-json-tools/`，保证目录内有非空的 `LICENSE` 与 `README.md`，并在 `plugins/yaohy2014.winc-json-tools.toml` 添加包含仓库 ID、`path = "plugins/winc-json-tools"`、版本 `1.2.3` 与完整 commit SHA 的登记条目。

## 许可

MIT，见 [LICENSE](LICENSE)。
