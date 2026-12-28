<p align="center"><img src="assets/banner.png" alt="Helldivers International" width="900"></p>
<h1 align="center">Helldivers International Randomizer</h1>
<p align="center"><em>Случайно выбирает голос и язык для каждого голосового слота Хеллдайвера. Дополнение к моду Helldivers International.</em></p>
<p align="center"><a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/latest/download/HelldiversInternational-Randomizer.exe"><img src="https://img.shields.io/badge/Download-Windows%20EXE-20804a?style=for-the-badge&logo=windows" alt="Download EXE"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/download/v2.2.0/HelldiversInternational-Randomizer-Linux-2.2.0.zip"><img src="https://img.shields.io/badge/Download-Linux%20ZIP-20804a?style=for-the-badge&logo=linux&logoColor=white" alt="Download Linux ZIP"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/actions"><img src="https://img.shields.io/github/actions/workflow/status/IHanfoxI/helldivers-international-randomizer-windows/build-randomizer.yml?branch=main&style=for-the-badge&logo=githubactions&label=Build" alt="Build status"></a></p>

| [English](README.md) | [Español · ES](README.es.md) | [Español LATAM · MS](README.ms.md) | [日本語 · JP](README.jp.md) | [Deutsch · DE](README.de.md) | [Français · FR](README.fr.md) | [Italiano · IT](README.it.md) | [Português · BP](README.bp.md) | [简体中文 · CN](README.cn.md) | [Русский · RU](README.ru.md) | [한국어 · KO](README.ko.md) |

---

<p align="center"><img src="docs/screenshots/helldivers.png" alt="Helldivers International Randomizer" width="900"></p>

## 🎮 Возможности

> **Нужен основной мод:** это приложение не работает отдельно. Сначала скачайте и установите [Helldivers International с Nexus Mods](https://www.nexusmods.com/helldivers2/mods/14183). Для девяти игровых языков используйте основной файл, а для русской или корейской озвучки — файл **Fandubs** на той же странице. Выберите папку установленного мода; если не используете Arsenal, сначала распакуйте архив. Мод и аудио в приложение не входят.

Программа случайно назначает тип голоса и язык четырём голосовым слотам Хеллдайверов, а затем записывает patch-файлы в папку данных Helldivers 2. Поддерживаются девять игровых языков, а также русская и корейская фан-озвучка, если они есть в выбранной версии мода.

Он также может рандомизировать файлы **Ship & Air** и **Mission** с той же страницы: каждый персонаж (Орёл-1, Пеликан-1, Buzzard, экипаж, солдаты SEAF, гражданские) получает случайный язык. Эти две папки необязательны. Солдаты SEAF получают язык для каждой роли и пола (командир отделения, медик, специалист, солдат), а гражданские — для каждого пола; для этого нужен файл Mission версии 11 или новее.

## ✨ Особенности

- Карточка для каждого Хеллдайвера, члена экипажа, самолёта и роли SEAF с флагом выпавшего языка.
- Сама находит игру и моды и показывает, что найдено и чего не хватает.
- Щёлкните по флагу, чтобы убрать язык из жеребьёвки. У разделов Helldivers, «Корабль и авиация» и «Миссия» свои отдельные списки.
- Понравился голос? Нажмите **Оставить**, и он не изменится в следующий раз.
- Нужен конкретный язык? Откройте меню языка на карточке и выберите его сами. При перемешивании он сохранится.
- Не знаете, что выбрать? Кнопка с динамиком проигрывает образец голоса, ничего не меняя.
- **Другой голос**: дайте любому Хеллдайверу голос другого, мужской или женский, на выбранном языке. Arsenal для этого не нужен.
- **Латиноамериканская испанская фан-озвучка** от Zalik02 (сделана с помощью ИИ, два женских голоса), если ваш файл **Fandubs** версии 15 или новее.
- **Случайно (микс)**: этот голос меняет язык от реплики к реплике. Выберите его вручную или добавьте в жеребьёвку. Он есть только у тех голосов, для которых его содержит ваш мод.
- **Убрать случайные голоса** возвращает настройки вашего менеджера модов.
- Можно также ввести код стратагемы стрелками на клавиатуре.
- Интерфейс на 11 языках.

<table>
<tr><td width="50%" align="center"><img src="docs/screenshots/ship-air.png" alt="Корабль и авиация"><br><b>Корабль и авиация</b></td><td width="50%" align="center"><img src="docs/screenshots/mission.png" alt="Миссия"><br><b>Миссия</b></td></tr>
<tr><td width="50%" align="center"><img src="docs/screenshots/folders.png" alt="Папки"><br><b>Папки</b></td><td width="50%" align="center"><img src="docs/screenshots/languages.png" alt="Интерфейс на 11 языках"><br><b>Интерфейс на 11 языках</b></td></tr>
</table>

## 🚀 Установка и запуск

1. Скачайте **HelldiversInternational-Randomizer.exe** кнопкой выше. В Linux скачайте **HelldiversInternational-Randomizer-Linux-2.2.0.zip** и распакуйте в свою папку.
2. Откройте программу. Она сама ищет игру и моды; если чего-то не хватает, откройте **Папки** и нажмите **Найти автоматически** или выберите папку вручную.
3. Выберите языки для жеребьёвки и нажмите **Перемешать всё**. В каждом разделе можно рандомизировать только этот мод или нажать **Оставить** у персонажа, чтобы сохранить его голос.
4. Запустите игру. Чтобы вернуть исходные настройки, используйте **Убрать случайные голоса**.

Если вы повторно развернули или обновили основной мод через Arsenal, снова запустите Randomizer.

## 🛡️ Исходный код и сборка

Программа написана на Rust и собирается GitHub Actions из этого репозитория. Игрового аудио в ней нет: она читает установленный мод и записывает patch-файлы.

**SHA-256 (Windows):** F50DA197CF269E440F7E3E4319F9098130CB5F82ED0B04BB3E03431DC8DD7E0B

**SHA-256 (Linux):** 792AD4EE9F58F47E3CEAD352DDA2AD10EC020BC6567D7B7557F6004135161872

[Исходный код](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/tree/main/src) · [Workflow сборки](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/blob/main/.github/workflows/build-randomizer.yml)
