# FontCrate 2.0.0 · GPUI Kit

## Windows x64

先完全退出旧版，包括托盘中的实例。首次试用建议备份 %LOCALAPPDATA%\FontCrate 数据目录，旧版用户也请留意 %LOCALAPPDATA%\FontLite。解压后运行 FontCrate.exe。GPUI 版和 Slint 版使用同一个数据库，标签、收藏、字体安装状态等操作会真实生效。请勿同时运行两个版本。

- 点击「添加目录」扫描本地文件夹，或从「导入字体」导入文件。左侧可切换状态、标签及来源。
- Ctrl + K 聚焦搜索。编辑上方样张文字，使用加减按钮调整字号。双击字体进入大图预览。
- Ctrl 多选，Shift 连选。选中多款后点击「并排比较」，每组最多三款。右键点击卡片或列表项可直接操作字体、导出、定位文件，添加或移除标签，也可选择「新建与管理标签」进入「更多」面板。右键点击已选字体保留多选。
- 具体标签下，「全部临时启用」只处理尚未启用且可用的字体。「全部停用」只处理临时启用的字体。两种状态并存时同时显示两个按钮。两者均忽略搜索筛选。TTC 和 OTC 集合按整个文件操作，可能影响未关联到该标签的其他字体。
- 灰点表示未启用，绿点表示临时启用，蓝点表示已安装，橙点表示来源不可用。混合选择时，底栏和右键菜单同时提供适用的临时启用与停用操作。括号中的数量表示这次操作适用的字体数。
- 扫描和校验先统计目录，再按当前目录的文件数量显示进度。
- 「卸载」只处理 FontCrate 安装的字体。退出时会停用临时字体，隐藏到托盘可以继续使用。
- Esc 关闭面板或取消确认。若异常退出，重启后检查「任务与结果」。程序日志保存在可执行文件旁的 logs 目录。

## 开发

保留压缩包内目录结构。新界面位于 src/FontCrate.GPUI，共用的 Rust 业务代码位于相邻的 FontCrate.Slint/src。GPUI 版无需编译 Slint。根目录发行脚本默认构建 GPUI 版。

在 src/FontCrate.GPUI 运行 cargo test --locked 和 cargo build --release --locked。Windows 原生构建需要 Windows SDK 的 fxc.exe，可用 GPUI_FXC_PATH 指定。Linux 需提供 XKB、XKB X11、XCB 和 FreeType 开发库及可用的 GPU 图形环境。Linux 调试可设置独立 XDG_DATA_HOME，Windows 字体安装和临时启用只在 Windows 生效。

交叉编译前，使用匹配 Cargo.lock 的 gpui_renderer_d3d11 源码中的 src/shaders.hlsl，按该依赖 build.rs 的规则用 fxc.exe 编译 16 个 CSO。将 GPUI_SHADERS_DIR 设为其目录再运行 cargo build --release --locked --target x86_64-pc-windows-gnu。不要分发非 Windows 主机调试交叉构建的空着色器。

依赖变化后运行 python notices.py 更新 Windows 依赖声明。许可证和第三方声明随包提供。
