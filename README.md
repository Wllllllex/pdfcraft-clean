# PdfCraft 去水印版（pdfcraft-clean）

基于开源 PDF 工具 [PdfCraft](https://github.com/storytold/pdfcraft) 0.23.1 的 Windows 改造版：

- 界面按 Adobe Acrobat 简体中文版重排（首屏 12 张功能卡、顶部「主页 / 工具 / 编辑 / 转换 / 电子签名」、右侧工具列）；
- 新增 **编辑 → 移除扫描标记**：一键去掉扫描全能王（CamScanner）打在扫描件上的角标小图、`扫描全能王 创建` 小字，以及叠在该位置的隐藏跳转链接（camscanner.com / intsig.com）；原文件不动，产物为 `<原名>_clean.pdf`。

> 本项目是个人改造版，与 PdfCraft 官方（ArtCraft / storytold）无关，也未获其背书。上游代码为 MIT OR Apache-2.0 双许可，见 `LICENSE-MIT`、`LICENSE-APACHE`、`NOTICE`、`ATTRIBUTION.md`。

## 截图

首屏（Acrobat 风格中文界面）：

![首屏](docs/screenshots/home.png)

移除扫描标记（左侧原扫描件带角标与「扫描全能王 创建」，右侧为清理后的 `_clean.pdf`）：

![移除扫描标记](docs/screenshots/remove-scan-stamp.png)

## 移除扫描标记是怎么做的

扫描全能王的角标不是注释、也不是水印图层，而是**普通页面内容**：一段小字「扫描全能王 创建」加一张很小的图像，另外还压着一个看不见的链接。常规的图片编辑框选不到它。

实现路径：

1. `crates/engine/src/commands.rs` 注册命令 `edit.remove_scan_stamp`；
2. `crates/ui-egui/src/menus.rs` 在「编辑」菜单里加菜单项；
3. `crates/ui-egui/src/commands.rs` 的 `remove_scan_stamp()` 调用同目录下的 `pdfcraft-cli.exe strip-scan-stamp <原文件>`，产物写到 `<原名>_clean.pdf`；
4. 同一处再跑 `strip_scan_stamp_links()`：用 CLI 的 `run --script` 打开干净副本，`link_list` 列出链接，删掉 URL 里含 `camscanner` / `intsig` 的链接（文档自身的链接保留）。

命令行等价操作：

```bash
pdfcraft-cli strip-scan-stamp 扫描件.pdf            # 生成 扫描件_clean.pdf
pdfcraft-cli strip-scan-stamp 目录/ --recursive     # 整目录批处理
pdfcraft-cli strip-scan-stamp a.pdf --in-place      # 就地覆盖（自行备份）
```

## 仓库结构

```
pdfcraft-clean/
├─ Cargo.toml                工作区（crates/*、apps/*、xtask）
├─ crates/                   PdfCraft 引擎与 UI（含本轮改造）
│   ├─ engine/src/commands.rs        命令表：edit.remove_scan_stamp
│   ├─ ui-egui/src/menus.rs          编辑菜单项
│   └─ ui-egui/src/commands.rs       调用 CLI + 清理扫描应用链接
├─ apps/                     pdfcraft（桌面端）、pdfcraft-cli、ocr-worker、web
├─ vendor/                   5 个原本走 git 依赖的 crate（已改为 path=）
├─ docs/                     上游开发文档 + 本项目的使用说明与截图
│   ├─ 使用说明.md
│   ├─ PATCHES.md            相对上游 0.23.1 的改动清单
│   ├─ upstream-README.md    上游 README 原文
│   └─ screenshots/
├─ install/                  便携发行包用的安装脚本（install.cmd / install.ps1）
├─ assets/ parity/ packaging/ tests/ xtask/
└─ README.md
```

## 构建

需要 Rust `stable-x86_64-pc-windows-gnu` 与 MSYS2（MinGW-w64），并自备下列依赖（**不随本仓库分发**）：

- `craft-libs`、`egui`、`winit`、`vectorcraft`、`winprint` 的 `vendor-git` checkout —— `Cargo.toml` 的 `[workspace.dependencies]` 与 `[patch.crates-io]` 里写的是构建机上的绝对路径，克隆后需改成自己的路径；
- 中文词条目录 `craft-i18n-*`，构建时用环境变量注入（见 `crates/ui-egui/build.rs`）。没有中文词条也能编，界面为英文。

```bash
export RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu
export CRAFT_I18N_DIR=/path/to/craft-i18n-866aff7
cargo build --release --target x86_64-pc-windows-gnu
# 产物：target/x86_64-pc-windows-gnu/release/pdfcraft.exe
```

`pdfcraft.exe` 运行时需要同目录的 `pdfcraft-cli.exe`（移除扫描标记依赖它）与 `pdfium.dll`。

## 安装（便携发行包）

`install/install.cmd` 双击即可：默认装到 `%LOCALAPPDATA%\Programs\PdfCraft`，注册「打开方式」，给 .pdf 挂独立文件图标，并在桌面建快捷方式。想装到别处：

```powershell
powershell -ExecutionPolicy Bypass -File install/install.ps1 -Target "D:\Apps\PdfCraft"
```

加 `-SetPdfDefault` 可把 .pdf 默认指向 PdfCraft（系统已有 UserChoice 时会保留原选择，需到「设置 → 默认应用」手动改一次）。卸载：删安装目录与桌面快捷方式，再删注册表键 `HKCU:\Software\Classes\Applications\pdfcraft.exe\DefaultIcon`。

## 已知缺口（重要）

1. **二进制未入库**：`pdfcraft.exe` 约 197 MB、`pdfcraft-cli.exe` 约 90 MB，单个文件超过 GitHub 100 MB 上限，因此这里只放源码，发行包另行分发。
2. **CLI 的 `strip-scan-stamp` 实现不在本快照里**：发行包中的 `pdfcraft-cli.exe` 带这个子命令（`pdfcraft-cli --help` 可见），但 `apps/pdfcraft-cli/` 源码里没有对应实现，说明当时的 CLI 改动未留存。用本仓库重新编译出的 CLI 不含该子命令，UI 会提示「未找到扫描标记」。补上它是后续第一项工作。
3. **依赖路径是构建机绝对路径**：见「构建」一节，不改 `Cargo.toml` 无法编译。
4. **中文词条未包含**：`craft-i18n.rev` 只记录上游 craft-i18n 的 commit（`866aff7…`），词条目录需自行准备。

## 使用范围与免责

仅用于清理**自己合法持有**的扫描件上由扫描软件自动附加的标记。不要用它去除他人作品的版权标识、权利管理信息，也不要用于规避取证或鉴识类水印；相关法律风险请自行确认并承担。

## 致谢

上游 PdfCraft 由 ArtCraft 社区开发（纯 Rust 实现的 PDF 阅读与编辑器），本仓库仅在其 0.23.1 源码上做了界面中文化与去除扫描标记的改造。第三方组件许可见 `licenses/`、`LICENSES.toml`、`ATTRIBUTION.md`。
