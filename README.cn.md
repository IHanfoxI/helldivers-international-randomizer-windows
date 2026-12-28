<p align="center"><img src="assets/banner.png" alt="Helldivers International" width="900"></p>
<h1 align="center">Helldivers International Randomizer</h1>
<p align="center"><em>为每个 Helldiver 语音槽随机选择语音类型和语言。本工具配合 Helldivers International 模组使用。</em></p>
<p align="center"><a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/latest/download/HelldiversInternational-Randomizer.exe"><img src="https://img.shields.io/badge/Download-Windows%20EXE-20804a?style=for-the-badge&logo=windows" alt="Download EXE"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/download/v2.2.0/HelldiversInternational-Randomizer-Linux-2.2.0.zip"><img src="https://img.shields.io/badge/Download-Linux%20ZIP-20804a?style=for-the-badge&logo=linux&logoColor=white" alt="Download Linux ZIP"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/actions"><img src="https://img.shields.io/github/actions/workflow/status/IHanfoxI/helldivers-international-randomizer-windows/build-randomizer.yml?branch=main&style=for-the-badge&logo=githubactions&label=Build" alt="Build status"></a></p>

| [English](README.md) | [Español · ES](README.es.md) | [Español LATAM · MS](README.ms.md) | [日本語 · JP](README.jp.md) | [Deutsch · DE](README.de.md) | [Français · FR](README.fr.md) | [Italiano · IT](README.it.md) | [Português · BP](README.bp.md) | [简体中文 · CN](README.cn.md) | [Русский · RU](README.ru.md) | [한국어 · KO](README.ko.md) |

---

<p align="center"><img src="docs/screenshots/helldivers.png" alt="Helldivers International Randomizer" width="900"></p>

## 🎮 功能

> **必需模组：** 本工具不能独立运行。请先从 [Nexus Mods 下载并安装 Helldivers International](https://www.nexusmods.com/helldivers2/mods/14183)。九种游戏内语言请使用主文件；需要俄语或韩语语音时，请使用同一页面上的 **Fandubs** 文件。请选择已安装的模组文件夹；如果不使用 Arsenal，请先解压下载的压缩包。Randomizer 不包含模组或音频。

为四个 Helldiver 语音槽随机分配语音类型和语言，并将 patch 文件写入 Helldivers 2 的 data 文件夹。支持游戏内九种语言；若所选模组包含俄语和韩语同人配音，也可以使用。

它还可以随机化同一页面上的 **Ship & Air** 和 **Mission** 文件：每个角色（鹰-1、鹈鹕-1、秃鹫、舰上人员、SEAF士兵、平民）都会随机分配一种语言。这两个文件夹是可选的。SEAF士兵按职责和性别（班长、医疗兵、专家、士兵）、平民按性别各分配一种语言；这需要 Mission 文件 11 版或更新版本。

## ✨ 特色

- 每位绝地潜兵、舰上人员、飞行器和 SEAF 职责都有自己的卡片，并显示抽到语言的国旗。
- 自动查找游戏和模组，并告诉您找到了什么、缺少什么。
- 点击国旗即可将该语言排除在抽取之外。Helldivers、舰船与空中、任务各有自己的列表。
- 喜欢某个语音？点击 **保留**，下次抽取时保持不变。
- 想要特定语言？打开卡片上的语言菜单自行选择，随机时会保留不变。
- 不确定选哪个？点击扬声器按钮即可试听该语音，不会更改任何设置。
- **使用其他声音**：可为任意绝地潜兵换上另一位的声音，不限男女，语言自选，无需使用 Arsenal。
- Zalik02 制作的**拉美西班牙语同人配音**（使用 AI 制作，两种女声），需要 **Fandubs** 文件 15 或更高版本。
- **随机（混合）**：该语音每句台词都会更换语言。可以手动选择，也可以加入抽取。仅在您的模组为该语音提供此选项时显示。
- **移除随机声音** 可恢复模组管理器中的设置。
- 也可以用方向键输入战备代码来随机。
- 界面支持 11 种语言。

<table>
<tr><td width="50%" align="center"><img src="docs/screenshots/ship-air.png" alt="舰船与空中"><br><b>舰船与空中</b></td><td width="50%" align="center"><img src="docs/screenshots/mission.png" alt="任务"><br><b>任务</b></td></tr>
<tr><td width="50%" align="center"><img src="docs/screenshots/folders.png" alt="文件夹"><br><b>文件夹</b></td><td width="50%" align="center"><img src="docs/screenshots/languages.png" alt="界面支持 11 种语言"><br><b>界面支持 11 种语言</b></td></tr>
</table>

## 🚀 安装与使用

1. 点击上方按钮下载 **HelldiversInternational-Randomizer.exe**。Linux 用户请下载 **HelldiversInternational-Randomizer-Linux-2.2.0.zip**，并解压到自己的文件夹。
2. 打开程序，它会自动查找游戏和模组；如有缺失，请进入 **文件夹**，点击 **自动查找** 或自行选择文件夹。
3. 选择参与抽取的语言，然后点击 **全部随机**。在每个分区中可以只随机该模组，也可以点击角色上的 **保留** 保留其语音。
4. 启动游戏。若要恢复原来的设置，请使用 **移除随机声音**。

若之后通过 Arsenal 重新部署或更新主模组，请再次运行 Randomizer。

## 🛡️ 源码与构建

本程序用 Rust 编写，由 GitHub Actions 从本仓库构建。程序不包含游戏音频：它读取已安装的模组并写入 patch 文件。

**SHA-256 (Windows):** F50DA197CF269E440F7E3E4319F9098130CB5F82ED0B04BB3E03431DC8DD7E0B

**SHA-256 (Linux):** 792AD4EE9F58F47E3CEAD352DDA2AD10EC020BC6567D7B7557F6004135161872

[源代码](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/tree/main/src) · [构建工作流](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/blob/main/.github/workflows/build-randomizer.yml)
