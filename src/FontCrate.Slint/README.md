# FontCrate 2.0.0

Windows x64 字体管理器。解压便携包，运行 `FontCrate.exe`。所有功能在同一进程中执行，SQLite 随程序静态编译。主窗口使用 Slint 和软件渲染，字体样张使用 Rustybuzz 排版和 Windows DirectWrite 栅格化。请完整保留仓库根目录的 LICENSE，编译时会嵌入程序。

先从托盘退出旧版，备份 `%LOCALAPPDATA%\FontCrate`。当此目录不存在且旧的 FontLite 目录存在时继续使用旧目录。打开旧库时会在事务内升级 v1 表结构。不要让新旧版同时打开同一份库。

功能图标来自 Lucide，由 Slint 将 `assets/icons` 下的 SVG 嵌入可执行文件，无需安装图标字体。

## 本地开发

在本目录使用 Rust 稳定工具链。Windows 使用 MSVC 和 Windows SDK，安装版另需 Inno Setup 6.5+。

```sh
cargo test --locked
cargo run --locked
cargo build --release --locked --target x86_64-pc-windows-msvc
```

Linux 调试版用 fontdue 栅格化样张。可用已安装的 MinGW-w64 和 Rust Windows GNU 目标交叉编译。

```sh
cargo build --release --locked --target x86_64-pc-windows-gnu
```

构建结果在 `target/<目标>/release/fontcrate.exe`。依赖变化后运行 `python3 notices.py` 并检查 NOTICE.txt。发布脚本和安装配置见 [安装与验收](../../docs/INSTALLER.zh-CN.md)。

## 模块

- main.rs、ui.rs 负责事件、选择、后台任务与 Slint 视图。
- library.rs、db.rs 和 SQL 脚本负责业务、扫描、索引、标注与数据库升级。
- render.rs、transfer.rs 负责预览排版和字体文件导入导出。
- windows.rs 负责单实例、托盘、系统字体状态、临时加载、用户注册、卸载和恢复。
- log.rs 负责应用目录内的诊断日志。

Windows 原生操作需要在真实桌面环境下验收。参见 [操作指南](../../docs/USAGE.zh-CN.md) 和 [界面验收](../../docs/UI-VERIFICATION.zh-CN.md)。
