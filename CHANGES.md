# 改动说明

## 1.2.4 → 1.2.5

- **Windows 可复现构建**：在 `.cargo/config.toml` 为 `x86_64-pc-windows-msvc` 增加 `-C link-arg=/Brepro`，使 PE 时间戳和 PDB GUID 由构建输入决定而不是构建时间；同一源码多次 CI 构建的 Windows 产物哈希一致。
- **版本与二进制**：升到 1.2.5，`bin/` 中的五个可执行文件重新取自 GitHub Actions 构建产物并提交。同步 `plugin.json`、`Cargo.toml`、`Cargo.lock`、CHANGELOG、README、AGENTS 与测试断言。

## 1.2.3 → 1.2.4

- **格式化行为**：`beautify` / `uglify` 改为先校验 JSON，再只重写无意义空白；重复键、整数形式的键顺序、数字字面量（`1.0`、`1e3`、长小数）和字符串转义（包括 `\ud800` 孤立代理项）均原样保留。无效 JSON 和顶层非对象/数组/null 仍原样返回。
- **性能**：解析对象时用 `HashMap` 检测重复键，避免大量键时的逐个查找。
- **版本与二进制**：升到 1.2.4；`bin/` 中的可执行文件改为从 GitHub Actions 构建产物提交，替换原先内嵌个人工具链路径的本地构建文件。工作流的 `release` 任务现在只对 `main`/`master` 运行，其他分支的 `workflow_dispatch` 只构建并上传产物。同步 `plugin.json`、`Cargo.toml`、`Cargo.lock`、CHANGELOG、README、AGENTS 与测试。

## 1.2.2 → 1.2.3

- **插件 ID**：恢复为 `yaohy2014.winc-json-tools`，与插件目录和可执行文件名保持一致；仓库仍是 `yaohy2014/winc-tools`，Registry 注册文件恢复为 `plugins/yaohy2014.winc-json-tools.toml`。命令、设置、权限、二进制和插件行为不变。
- **版本**：从 1.2.2 升到 1.2.3，因为 `v1.2.2` 已发布，工作流拒绝覆盖已有 Release。同步 `plugin.json`、`Cargo.toml`、`Cargo.lock`、CHANGELOG、README、AGENTS 与测试断言。

## 1.2.1 → 1.2.2

- **插件 ID**：从 `yaohy2014.winc-json-tools` 改为 `yaohy2014.winc-tools`，与改名的仓库 `yaohy2014/winc-tools` 对齐；Registry 注册文件相应改为 `plugins/yaohy2014.winc-tools.toml`。命令、设置、权限、二进制和插件行为不变。
- **版本**：从 1.2.1 升到 1.2.2，因为 `v1.2.1` 已发布，工作流拒绝覆盖已有 Release。同步 `plugin.json`、`Cargo.toml`、`Cargo.lock`、CHANGELOG、README、AGENTS 与测试断言。

## 1.2.0 → 1.2.1

v1.2.0 的 Release 已经包含 Linux/macOS 可执行文件（都在插件 ZIP 里），但发布工作流只附带了这一个插件 ZIP；参考仓库是 code 插件，把六个平台的二进制分别作为 Release 附件供 `main.binaries` 下载。本次只调整发布附件和版本号，插件行为没变。

- **发布附件**：`.github/workflows/build.yml` 的 release 任务现在额外生成并上传五个平台压缩包：`winc-json-tools-windows-x64.zip`、`winc-json-tools-macos-x64.zip`、`winc-json-tools-macos-arm64.zip`、`winc-json-tools-linux-x64.zip`、`winc-json-tools-linux-arm64.zip`。每个包里是 `bin/` 中对应的已提交二进制（Unix 包里命名为 `winc-json-tools`，Windows 包里为 `winc-json-tools.exe`，权限 755）。插件 ZIP 仍然包含全部二进制，是安装用的包；平台附件是同一批二进制的手动下载副本。
- **版本**：从 1.2.0 升到 1.2.1，因为 v1.2.0 已发布，工作流会拒绝覆盖已有 Release。同步 `plugin.json`、`Cargo.toml`、`Cargo.lock`、CHANGELOG、README、测试断言。
- **说明**：Windows ARM64 仍通过 x64 模拟运行 Windows x64 二进制，所以没有单独的 `windows-arm64` 附件。

版本 1.1.0 → 1.2.0。JSON 解析、格式化、转义等命令行为没变，命令和设置也没动，新增 macOS 和 Linux 支持。

- **平台**：清单的 `platforms` 从 `["windows"]` 改为 `["macos", "linux", "windows"]`。十条命令的 `command` 改为按系统分键的对象：Windows 仍是 `bin/winc-json-tools.exe`，macOS 和 Linux 使用 `bin/winc-json-tools-unix`。
- **二进制**：`bin/` 里提交六个文件：Windows x64 的 `winc-json-tools.exe`（Windows on ARM 通过 x64 模拟运行），macOS x64/arm64 的 `winc-json-tools-macos-x64`/`-arm64`，Linux x64/arm64 的静态 musl 可执行文件 `winc-json-tools-linux-x64`/`-arm64`，以及 Unix 启动脚本 `winc-json-tools-unix`。启动脚本按 `uname -s`/`uname -m` 选择对应的二进制。
- **命名坑**：启动脚本不能叫 `bin/winc-json-tools`，在 Windows/MSYS 上它会和 `bin/winc-json-tools.exe` 撞名被当成同一个文件，所以叫 `winc-json-tools-unix`。Unix 的脚本和二进制需要在 git 里标记为可执行文件（`100755`）。
- **权限**：从一条 `process` 权限变成两条：`${plugin:dir}/bin/winc-json-tools.exe` 和 `${plugin:dir}/bin/winc-json-tools-unix`，与命令目标一致。
- **CI**：参考 `xrr2016/winc-file-size` 的构建矩阵重写了 `.github/workflows/build.yml`。`check` 不变；`build` 用矩阵编译 Windows x64、Linux x64/arm64（`rust-lld` 链接静态 musl）、macOS x64/arm64，运行主机测试，在能运行的平台上对已提交二进制做冒烟检查，并把新构建的二进制作为工作流附件上传；`release` 仍用已提交的插件文件（现在包含 `bin/` 里的全部文件：五个可执行文件加一个启动脚本）打确定性 ZIP 并发布 `v<version>`。工作流仍然不提交、不推送二进制：声明式插件不能用 `main.binaries`，二进制必须留在 `bin/` 里；改源码后从本地或工作流附件更新 `bin/` 再随 PR 提交。
- **测试**：更新清单断言；检查每条命令的目标文件存在、启动脚本内容正确，以及每个已提交二进制的 PE/ELF/Mach-O 文件头和机器类型。
- **文档与版本**：版本升到 1.2.0，同步 `plugin.json`、`Cargo.toml`、`Cargo.lock`、CHANGELOG、中英文 README、根 README、两份 AGENTS.md。
