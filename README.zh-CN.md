<p align="center">
  <img src="fontcrate.png" alt="FontCrate Logo" width="144" />
</p>

<h1 align="center">FontCrate</h1>

<p align="center">简体中文 · <a href="README.md">English</a></p>

FontCrate 是一款 Windows 字体管理工具，可以直接预览文件夹里的字体，挑好后再临时启用。支持 Windows 10 1809 及以上版本和 Windows 11（x64），界面为简体中文。

## 为什么做 FontCrate

我是个设计师。以前收集到喜欢的字体，我就直接装进系统里。装得多了，每次打开 Photoshop 或 Illustrator，光是等软件把字体列表加载完就得花上好一会儿。

后来我用 MainType 管理字体。它的功能很全，但对我来说有点重，很多功能我平时都用不上。

拿做海报来说，我想先把标题打进去，看看换几种字体是什么效果。选好了，就把这张海报要用的几款字体一起启用。交稿后可以关掉，哪天要改稿，按项目就能把当时用的字体找回来。

我想要的其实就这么几步，所以借助 AI，照着自己的习惯做了 FontCrate。

## 程序截图

![FontCrate 的品牌设计标签、字体网格和右侧样张预览](website/assets/library.png)

| 批量操作 | 深色模式 |
|:---:|:---:|
| ![多选字体后通过右键菜单导出或管理标签](website/assets/menu.png) | ![深色主题下的字体列表和字符预览](website/assets/dark.png) |

## 开始使用

从 [GitHub Releases](https://github.com/hwangzhun/FontCrate/releases) 选择 Windows x64 版本。

- **安装版**运行 `FontCrate-Setup-<版本>-win-x64.exe`，安装后从开始菜单启动。默认安装到当前用户的 `%LOCALAPPDATA%\Programs\FontCrate`，无需管理员权限。当前安装包未签名，Windows 可能显示 SmartScreen 提示。
- **便携版**解压后直接运行 `FontCrate.exe`。

## 按项目管理字体

1. 点击“添加目录”，选择字体文件夹。扫描只建立索引，不会安装字体。支持 TTF、OTF、TTC 和 OTC。也可以选择“导入字体”，把选中的文件复制到应用管理的目录里。
2. 搜索字体名称，或按来源、标签、收藏和状态筛选。输入要排版的文字，按住 Ctrl 多选，最多可以并排比较三款字体。双击字体可以查看大样和字形。
3. 给选好的字体加上同一个项目标签。打开标签，点击“全部临时启用”。如果只需要其中几款，选中后点击“临时启用”。有些设计软件会缓存字体列表，可能需要重新打开才能看到新字体。
4. 做完后，打开项目标签，点击“全部停用”。下次改稿时，打开原来的标签就能重新启用这组字体。

需要交接项目时，可以右键导出选中的字体，或将整个标签下的字体打包成 ZIP。分享前请确认字体授权允许转交。

## 临时启用和安装有什么区别？

- **临时启用**适合试字或短期项目。最小化到托盘后字体仍然可用，正常退出程序时会自动停用。TTC 和 OTC 字体集合按整个文件启用或停用。
- **安装**适合经常用的字体。字体会安装到当前 Windows 用户，退出程序后仍然可用。FontCrate 只能卸载由它安装的字体。

移除来源或删除标签不会删除原始字体文件。文件夹里的字体有变化时，可以在“管理来源”中选择“扫描当前”或“全部扫描”。

## 升级和卸载

升级或卸载前，请从托盘菜单选择“退出并停用临时字体”。升级前建议备份已有数据目录。卸载程序会保留字体库、设置、原始字体文件和已安装到当前用户的字体。

## 技术说明

FontCrate 用 Rust 编写，界面使用 GPUI Kit，字体库索引保存在 SQLite 中，字体渲染使用 Windows DirectWrite。

## 作者与许可证

[Hwangzhun](https://github.com/hwangzhun) · [GNU GPL v3（GPL-3.0-only）](LICENSE)
