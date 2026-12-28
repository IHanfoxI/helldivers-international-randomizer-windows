<p align="center"><img src="assets/banner.png" alt="Helldivers International" width="900"></p>
<h1 align="center">Helldivers International Randomizer</h1>
<p align="center"><em>Randomize the voice and language of each Helldiver slot. A companion utility for the Helldivers International mod.</em></p>
<p align="center"><a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/latest/download/HelldiversInternational-Randomizer.exe"><img src="https://img.shields.io/badge/Download-Windows%20EXE-20804a?style=for-the-badge&logo=windows" alt="Download EXE"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/download/v2.2.0/HelldiversInternational-Randomizer-Linux-2.2.0.zip"><img src="https://img.shields.io/badge/Download-Linux%20ZIP-20804a?style=for-the-badge&logo=linux&logoColor=white" alt="Download Linux ZIP"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/actions"><img src="https://img.shields.io/github/actions/workflow/status/IHanfoxI/helldivers-international-randomizer-windows/build-randomizer.yml?branch=main&style=for-the-badge&logo=githubactions&label=Build" alt="Build status"></a></p>

| [English](README.md) | [Español · ES](README.es.md) | [Español LATAM · MS](README.ms.md) | [日本語 · JP](README.jp.md) | [Deutsch · DE](README.de.md) | [Français · FR](README.fr.md) | [Italiano · IT](README.it.md) | [Português · BP](README.bp.md) | [简体中文 · CN](README.cn.md) | [Русский · RU](README.ru.md) | [한국어 · KO](README.ko.md) |

---

<p align="center"><img src="docs/screenshots/helldivers.png" alt="Helldivers International Randomizer" width="900"></p>

## 🎮 What it does

> **Required mod:** This companion app does not work by itself. First download and install [Helldivers International from Nexus Mods](https://www.nexusmods.com/helldivers2/mods/14183). Use the main file for the nine in-game languages, or the **Fandubs** file on that page for Russian or Korean voices. Select the installed mod folder; if you do not use Arsenal, extract the downloaded mod archive first. The Randomizer does not include the mod or its audio.

Randomizes voice type and language across the four Helldiver voice slots, then writes patch files into the Helldivers 2 data folder. Supports all nine in-game languages and, when included in the selected mod, Russian and Korean fandubs.

It can also randomize the **Ship & Air** and **Mission** files of the same mod page: each character (Eagle-1, Pelican-1, Buzzard, ship crew, SEAF troopers, civilians) gets a random language. Those two folders are optional. SEAF troopers get a language per role and gender (squad leader, medic, specialist, trooper) and civilians one per gender; that needs the Mission file version 11 or newer.

## ✨ Features

- A card for every Helldiver, ship crew member, aircraft and SEAF role, with the flag of the language it got.
- Finds the game and your mods by itself, and tells you what it found and what is missing.
- Click a flag to leave that language out of the draw. Helldivers, Ship & Air and Mission each keep their own list.
- Like a voice? Press **Keep** and it stays the same the next time you randomize.
- Want a specific voice? Open the language menu on its card and pick it yourself. It stays kept when you randomize.
- Not sure which one? The speaker button plays a sample of that voice, without changing anything.
- **Use another voice**: give any Helldiver another Helldiver's voice, man or woman, in the language you pick. No need for Arsenal.
- **Latin American Spanish fan dub** by Zalik02 (made with AI, two female voices), when your **Fandubs** file is version 15 or later.
- **Random (mixed)**: that voice changes language from line to line. Pick it by hand, or let it into the draw. It shows up only on the voices for which your mod includes it.
- **Remove random voices** brings back the setup from your mod manager.
- You can also randomize by entering the stratagem code with the arrow keys.
- Interface in 11 languages.

<table>
<tr><td width="50%" align="center"><img src="docs/screenshots/ship-air.png" alt="Ship & Air"><br><b>Ship & Air</b></td><td width="50%" align="center"><img src="docs/screenshots/mission.png" alt="Mission"><br><b>Mission</b></td></tr>
<tr><td width="50%" align="center"><img src="docs/screenshots/folders.png" alt="Folders"><br><b>Folders</b></td><td width="50%" align="center"><img src="docs/screenshots/languages.png" alt="Interface in 11 languages"><br><b>Interface in 11 languages</b></td></tr>
</table>

## 🚀 Install and use

1. Download **HelldiversInternational-Randomizer.exe** with the button above. On Linux, download **HelldiversInternational-Randomizer-Linux-2.2.0.zip** and extract it into a folder of your own.
2. Open it. It looks for the game and your mods by itself; if something is missing, go to **Folders** and press **Find automatically** or choose the folder yourself.
3. Pick the languages for the draw and press **Randomize everything**. In each section you can randomize only that mod, or press **Keep** on a character to hold its voice.
4. Start the game. To go back to your original setup, use **Remove random voices**.

If you deploy or update the main mod through Arsenal afterward, run the Randomizer again.

## 🛡️ Source and build

The app is written in Rust and built from this repository by GitHub Actions. It contains no game audio: it reads your installed mod and writes patch files.

**SHA-256 (Windows):** F50DA197CF269E440F7E3E4319F9098130CB5F82ED0B04BB3E03431DC8DD7E0B

**SHA-256 (Linux):** 792AD4EE9F58F47E3CEAD352DDA2AD10EC020BC6567D7B7557F6004135161872

[Source code](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/tree/main/src) · [Build workflow](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/blob/main/.github/workflows/build-randomizer.yml)

## ✍️ Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

**Status:** application pending. Current releases are not signed yet.

- **Committers and reviewers:** [IHanfoxI](https://github.com/IHanfoxI)
- **Approvers:** [IHanfoxI](https://github.com/IHanfoxI)

**Privacy:** This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

## 📄 License

The source code is released under the [MIT License](LICENSE). This does not cover third-party material: the fonts are under the [SIL Open Font License](assets/fonts/OFL.txt) and the flags under [their own MIT license](assets/ui/FLAGS-LICENSE.txt). The character artwork is fan art based on Helldivers 2; Helldivers and its characters belong to their respective owners.
