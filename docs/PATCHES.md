# 相对上游 PdfCraft 0.23.1 的改动清单

改造日期 2026-12-18，基线为 [storytold/pdfcraft](https://github.com/storytold/pdfcraft) 0.23.1（`Cargo.toml` 的 `version = "0.23.1"`）。

## 一、新增功能：移除扫描标记

| 文件 | 位置 | 改动 |
|---|---|---|
| `crates/engine/src/commands.rs` | 命令表（约第 218 行） | 注册 `edit.remove_scan_stamp`（分组 Modification，图标 eraser） |
| `crates/ui-egui/src/menus.rs` | 约第 35 行 | 「编辑」菜单加「移除扫描标记」 |
| `crates/ui-egui/src/commands.rs` | 约第 440 行分发，约 480 行起实现 | `"edit.remove_scan_stamp" => self.remove_scan_stamp(ctx)`；新增 `remove_scan_stamp()` 与 `strip_scan_stamp_links()` |

`remove_scan_stamp()` 的流程：取当前文档路径 → 找同目录 `pdfcraft-cli.exe` → 拒绝已带 `_clean` 后缀的副本 → 关掉同名旧标签并删除旧产物 → 执行 `pdfcraft-cli strip-scan-stamp <path>` → 成功后 `strip_scan_stamp_links()` 清理 `camscanner` / `intsig` 链接 → 打开产物并提示。wasm 目标下该命令提示「需要桌面版」。

`strip_scan_stamp_links()` 的流程：往临时目录写 steps JSON（`doc_open` → `link_list`）→ `pdfcraft-cli run --script … --root <父目录> --report` → 收集 URL 含 `camscanner` / `intsig` 的链接（页号 + 序号）→ 再跑一次 `run --script` 删除这些链接并保存。

## 二、界面中文化 / Acrobat 风格重排

| 文件 | 改动 |
|---|---|
| `crates/ui-egui/src/home.rs` | Acrobat 风格首屏：12 张功能卡、3 张置灰 |
| `crates/ui-egui/src/menus.rs` | 顶部「主页 / 工具 / 编辑 / 转换 / 电子签名」 |
| `crates/ui-egui/src/app.rs` | 首屏与模式切换接线 |
| `crates/ui-egui/src/chrome/mode_bar.rs` | 顶部模式栏 |
| `crates/ui-egui/src/panels/side_panels.rs` | 右侧工具列 |

中文词条来自 `craft-i18n` 目录（构建时用 `CRAFT_I18N_DIR` 注入），不在本仓库内。

## 三、本仓库的整理性改动（非功能）

- 删除 `Cargo.toml.bak-nogit`；
- 上游 `README.md` 移至 `docs/upstream-README.md`，根目录改为本项目 README；
- 新增 `docs/使用说明.md`、`docs/PATCHES.md`、`docs/screenshots/`；
- 安装脚本收纳到 `install/`（`install.ps1`、`install.cmd`），`install.cmd` 内的脚本名同步改为 `install.ps1`；
- `.gitignore` 增加编译产物与发行包目录规则。

## 四、未随仓库提供

- `pdfcraft.exe`（约 197 MB）、`pdfcraft-cli.exe`（约 90 MB）、`pdfium.dll`（约 7.5 MB）——发行包另行分发；
- `apps/pdfcraft-cli/` 中 `strip-scan-stamp` 子命令的实现（发行包 exe 中存在，源码未留存，属已知缺口）；
- `craft-libs` / `egui` / `winit` / `vectorcraft` / `winprint` 的 `vendor-git` 依赖与中文词条目录。
