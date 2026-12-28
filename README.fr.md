<p align="center"><img src="assets/banner.png" alt="Helldivers International" width="900"></p>
<h1 align="center">Helldivers International Randomizer</h1>
<p align="center"><em>Attribuez au hasard une voix et une langue à chaque emplacement Helldiver. Outil compagnon du mod Helldivers International.</em></p>
<p align="center"><a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/latest/download/HelldiversInternational-Randomizer.exe"><img src="https://img.shields.io/badge/Download-Windows%20EXE-20804a?style=for-the-badge&logo=windows" alt="Download EXE"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/download/v2.2.0/HelldiversInternational-Randomizer-Linux-2.2.0.zip"><img src="https://img.shields.io/badge/Download-Linux%20ZIP-20804a?style=for-the-badge&logo=linux&logoColor=white" alt="Download Linux ZIP"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/actions"><img src="https://img.shields.io/github/actions/workflow/status/IHanfoxI/helldivers-international-randomizer-windows/build-randomizer.yml?branch=main&style=for-the-badge&logo=githubactions&label=Build" alt="Build status"></a></p>

| [English](README.md) | [Español · ES](README.es.md) | [Español LATAM · MS](README.ms.md) | [日本語 · JP](README.jp.md) | [Deutsch · DE](README.de.md) | [Français · FR](README.fr.md) | [Italiano · IT](README.it.md) | [Português · BP](README.bp.md) | [简体中文 · CN](README.cn.md) | [Русский · RU](README.ru.md) | [한국어 · KO](README.ko.md) |

---

<p align="center"><img src="docs/screenshots/helldivers.png" alt="Helldivers International Randomizer" width="900"></p>

## 🎮 Fonctionnalités

> **Mod requis :** cette application compagnon ne fonctionne pas seule. Téléchargez et installez d’abord [Helldivers International depuis Nexus Mods](https://www.nexusmods.com/helldivers2/mods/14183). Utilisez le fichier principal pour les neuf langues du jeu et le fichier **Fandubs** de la même page pour les voix russe ou coréenne. Sélectionnez le dossier du mod installé ; sans Arsenal, extrayez d’abord l’archive téléchargée. Le Randomizer ne contient ni le mod ni ses fichiers audio.

L’outil choisit au hasard le type de voix et la langue pour les quatre emplacements Helldiver, puis écrit les fichiers patch dans le dossier de données de Helldivers 2. Il prend en charge les neuf langues du jeu et, si le mod les contient, les fandubs russe et coréen.

Il peut aussi randomiser les fichiers **Ship & Air** et **Mission** de la même page : chaque personnage (Eagle-1, Pelican-1, Buzzard, équipage, soldats SEAF, civils) reçoit une langue au hasard. Ces deux dossiers sont facultatifs. Les SEAF reçoivent une langue par rôle et par genre (chef d'escouade, médecin, spécialiste, soldat) et les civils une par genre ; il faut pour cela le fichier Mission en version 11 ou plus.

## ✨ Points forts

- Une carte pour chaque Helldiver, membre d’équipage, appareil et rôle SEAF, avec le drapeau de la langue obtenue.
- Trouve seul le jeu et vos mods, et indique ce qui a été trouvé et ce qui manque.
- Cliquez sur un drapeau pour retirer cette langue du tirage. Helldivers, Vaisseau et air et Mission ont chacun leur propre liste.
- Une voix vous plaît ? Cliquez sur **Garder** et elle reste la même au prochain tirage.
- Vous voulez une langue précise ? Ouvrez le menu de langue de la carte et choisissez-la vous-même. Elle est gardée au prochain tirage.
- Vous hésitez ? Le bouton haut-parleur joue un extrait de cette voix, sans rien changer.
- **Utiliser une autre voix** : donnez à n’importe quel Helldiver la voix d’un autre, homme ou femme, dans la langue de votre choix. Sans passer par Arsenal.
- **Fandub espagnol latino-américain** de Zalik02 (fait avec l’IA, deux voix féminines), si votre fichier **Fandubs** est en version 15 ou plus.
- **Aléatoire (mélange)** : cette voix change de langue d’une réplique à l’autre. Choisissez-le à la main ou incluez-le dans le tirage. Il n’apparaît que pour les voix pour lesquelles votre mod le contient.
- **Retirer les voix aléatoires** rétablit la configuration de votre gestionnaire de mods.
- Vous pouvez aussi lancer le tirage en saisissant le code de stratagème avec les flèches.
- Interface en 11 langues.

<table>
<tr><td width="50%" align="center"><img src="docs/screenshots/ship-air.png" alt="Vaisseau et air"><br><b>Vaisseau et air</b></td><td width="50%" align="center"><img src="docs/screenshots/mission.png" alt="Mission"><br><b>Mission</b></td></tr>
<tr><td width="50%" align="center"><img src="docs/screenshots/folders.png" alt="Dossiers"><br><b>Dossiers</b></td><td width="50%" align="center"><img src="docs/screenshots/languages.png" alt="Interface en 11 langues"><br><b>Interface en 11 langues</b></td></tr>
</table>

## 🚀 Installation et utilisation

1. Téléchargez **HelldiversInternational-Randomizer.exe** avec le bouton ci-dessus. Sous Linux, téléchargez **HelldiversInternational-Randomizer-Linux-2.2.0.zip** et décompressez-le dans un dossier à vous.
2. Ouvrez-le. Il cherche seul le jeu et vos mods ; s’il manque quelque chose, allez dans **Dossiers** et cliquez sur **Chercher automatiquement** ou choisissez le dossier vous-même.
3. Choisissez les langues du tirage et cliquez sur **Tout tirer au sort**. Dans chaque section, vous pouvez ne tirer que ce mod, ou cliquer sur **Garder** sur un personnage pour garder sa voix.
4. Lancez le jeu. Pour revenir à votre configuration d’origine, utilisez **Retirer les voix aléatoires**.

Si vous redéployez ou mettez à jour le mod principal dans Arsenal, relancez le Randomizer ensuite.

## 🛡️ Code source et compilation

L’application est écrite en Rust et compilée par GitHub Actions à partir de ce dépôt. Elle ne contient aucun audio du jeu : elle lit le mod installé et écrit les fichiers patch.

**SHA-256 (Windows):** F50DA197CF269E440F7E3E4319F9098130CB5F82ED0B04BB3E03431DC8DD7E0B

**SHA-256 (Linux):** 792AD4EE9F58F47E3CEAD352DDA2AD10EC020BC6567D7B7557F6004135161872

[Code source](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/tree/main/src) · [Workflow de compilation](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/blob/main/.github/workflows/build-randomizer.yml)
