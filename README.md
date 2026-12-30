<p align="center">
  <img src="fontcrate.png" alt="FontCrate Logo" width="144" />
</p>

<h1 align="center">FontCrate</h1>

<p align="center"><a href="README.zh-CN.md">简体中文</a> · English</p>

FontCrate is a Windows font manager. You can preview fonts straight from a folder and temporarily activate the ones you pick. It runs on Windows 10 version 1809 or later and Windows 11 (x64). The app interface is currently in Simplified Chinese.

## Why I made FontCrate

I’m a designer. I used to install every font I liked. As my collection grew, I found myself waiting for Photoshop or Illustrator to load the font list every time I opened either app.

I started using MainType to manage my fonts. It does a lot, but it felt a bit heavy for my day-to-day work. I rarely touched many of its features.

When I’m working on a poster, for example, I want to type in the headline and see how it looks in a few different typefaces. Once I’ve made my picks, I want to activate those fonts together and turn them off after delivery. If the client comes back with changes, I want to find the same fonts under the project name.

That’s pretty much all I needed, so I used AI to help me build FontCrate around the way I work.

## Screenshots

![FontCrate grid of fonts for a branding project with a type preview on the right](website/assets/library.png)

| Bulk actions | Dark mode |
|:---:|:---:|
| ![Context menu for exporting or tagging multiple selected fonts](website/assets/menu.png) | ![Font list and character preview in the dark theme](website/assets/dark.png) |

## Getting started

Choose a Windows x64 package from [GitHub Releases](https://github.com/hwangzhun/FontCrate/releases).

- **Installer** — Run `FontCrate-Setup-<version>-win-x64.exe`, then open FontCrate from the Start menu. It installs to `%LOCALAPPDATA%\Programs\FontCrate` for the current user without administrator privileges. The installer is unsigned, so Windows may display a SmartScreen warning.
- **Portable** — Extract the archive and run `FontCrate.exe`.

## Managing fonts by project

1. Click **添加目录** (Add folder) and choose a folder. Scanning indexes TTF, OTF, TTC and OTC files without installing them. To copy selected files into a folder managed by FontCrate, choose **导入字体** (Import fonts).
2. Search by name or filter by source, tag, favorites or status. Type your own text and hold Ctrl to select up to three fonts for a side-by-side comparison. Double-click a font to see a larger sample and its glyphs.
3. Give your picks the same project tag. Open the tag and click **全部临时启用** (Activate all temporarily). For a subset, select the fonts and click **临时启用** (Activate temporarily). Some design apps cache their font lists and may need a restart.
4. When you’re done, open the project tag and click **全部停用** (Deactivate all). Reopen the tag to activate the same set for revisions.

To hand off a project, right-click to export selected fonts or export an entire tag as a ZIP file. Check that the font licenses allow sharing first.

## Temporary activation or installation?

- **Temporary activation** works well for trying fonts or working on a single project. Fonts stay active while FontCrate is in the system tray and deactivate when you quit normally. TTC and OTC collections activate and deactivate as a whole file.
- **Installation** keeps frequently used fonts available to your Windows account after you quit. FontCrate can only uninstall fonts it installed.

Removing a source or deleting a tag leaves the original files in place. When a folder changes, open **管理来源** (Manage sources) and choose **扫描当前** (Scan current) or **全部扫描** (Scan all).

## Updating and uninstalling

Before updating or uninstalling, choose **退出并停用临时字体** (Quit and deactivate temporary fonts) from the tray menu. Back up your data directory before upgrading. The uninstaller keeps your library, settings, original files and fonts installed for your Windows account.

## Technical notes

FontCrate is written in Rust. It uses GPUI Kit for the interface, SQLite for the font index and Windows DirectWrite for font rendering.

## Author and license

[Hwangzhun](https://github.com/hwangzhun) · [GNU GPL v3 (GPL-3.0-only)](LICENSE)
