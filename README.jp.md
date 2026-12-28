<p align="center"><img src="assets/banner.png" alt="Helldivers International" width="900"></p>
<h1 align="center">Helldivers International Randomizer</h1>
<p align="center"><em>ヘルダイバーの各音声枠に音声タイプと言語をランダムに割り当てるツールです。Helldivers International MODと併用します。</em></p>
<p align="center"><a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/latest/download/HelldiversInternational-Randomizer.exe"><img src="https://img.shields.io/badge/Download-Windows%20EXE-20804a?style=for-the-badge&logo=windows" alt="Download EXE"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/download/v2.2.0/HelldiversInternational-Randomizer-Linux-2.2.0.zip"><img src="https://img.shields.io/badge/Download-Linux%20ZIP-20804a?style=for-the-badge&logo=linux&logoColor=white" alt="Download Linux ZIP"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/actions"><img src="https://img.shields.io/github/actions/workflow/status/IHanfoxI/helldivers-international-randomizer-windows/build-randomizer.yml?branch=main&style=for-the-badge&logo=githubactions&label=Build" alt="Build status"></a></p>

| [English](README.md) | [Español · ES](README.es.md) | [Español LATAM · MS](README.ms.md) | [日本語 · JP](README.jp.md) | [Deutsch · DE](README.de.md) | [Français · FR](README.fr.md) | [Italiano · IT](README.it.md) | [Português · BP](README.bp.md) | [简体中文 · CN](README.cn.md) | [Русский · RU](README.ru.md) | [한국어 · KO](README.ko.md) |

---

<p align="center"><img src="docs/screenshots/helldivers.png" alt="Helldivers International Randomizer" width="900"></p>

## 🎮 機能

> **必須MOD:** このアプリ単体では動作しません。まず [Nexus Mods から Helldivers International](https://www.nexusmods.com/helldivers2/mods/14183) をダウンロードしてインストールしてください。ゲーム内9言語にはメインファイルを、ロシア語・韓国語音声には同ページの **Fandubs** ファイルを使用します。インストール済みMODのフォルダーを選択してください。Arsenalを使わない場合は、先にダウンロードしたアーカイブを展開します。RandomizerにMOD本体や音声は含まれません。

4つのヘルダイバー音声枠に音声タイプと言語をランダムに割り当て、Helldivers 2 の data フォルダーに patch ファイルを書き込みます。ゲーム内の9言語に対応し、選択したMODに含まれる場合はロシア語と韓国語のファンダブも利用できます。

同じページの **Ship & Air** と **Mission** ファイルもランダマイズできます。各キャラクター（イーグル1、ペリカン1、バザード、乗組員、SEAF兵、民間人）にランダムな言語が割り当てられます。この2つのフォルダーは任意です。SEAF兵は役割と性別ごと（分隊長、衛生兵、特技兵、兵士）、民間人は性別ごとに言語が割り当てられます。これにはMissionファイルのバージョン11以降が必要です。

## ✨ 特長

- ヘルダイバー、乗組員、航空機、SEAFの役割ごとにカードがあり、割り当てられた言語の国旗が表示されます。
- ゲームとMODを自動で探し、見つかったものと足りないものを知らせます。
- 国旗をクリックすると、その言語を抽選から外せます。Helldivers、艦艇・航空、ミッションのリストはそれぞれ別です。
- 気に入った声は **固定** を押すと、次の抽選でもそのまま残ります。
- 特定の言語にしたいときは、カードの言語メニューから自分で選べます。ランダム化しても固定されたままです。
- 迷ったら、スピーカーのボタンでその声のサンプルを聞けます。設定は何も変わりません。
- **別の声を使う**：どのヘルダイバーにも、男女を問わず別のヘルダイバーの声を好きな言語で設定できます。Arsenal は不要です。
- Zalik02 による**中南米スペイン語のファン吹き替え**（AI制作、女性の声2種）。**Fandubs** ファイルのバージョン15以降が必要です。
- **ランダム（混合）**：その声はセリフごとに言語が変わります。自分で選ぶことも、抽選に入れることもできます。MODに含まれている声にだけ表示されます。
- **ランダムな声を削除** でMODマネージャーの設定に戻せます。
- 矢印キーで戦略支援コードを入力してもランダム化できます。
- 11言語のインターフェース。

<table>
<tr><td width="50%" align="center"><img src="docs/screenshots/ship-air.png" alt="艦艇・航空"><br><b>艦艇・航空</b></td><td width="50%" align="center"><img src="docs/screenshots/mission.png" alt="ミッション"><br><b>ミッション</b></td></tr>
<tr><td width="50%" align="center"><img src="docs/screenshots/folders.png" alt="フォルダ"><br><b>フォルダ</b></td><td width="50%" align="center"><img src="docs/screenshots/languages.png" alt="11言語のインターフェース"><br><b>11言語のインターフェース</b></td></tr>
</table>

## 🚀 インストールと使い方

1. 上のボタンから **HelldiversInternational-Randomizer.exe** をダウンロードします。Linux の場合は **HelldiversInternational-Randomizer-Linux-2.2.0.zip** をダウンロードし、自分のフォルダーに展開します。
2. 起動すると、ゲームとMODを自動で探します。見つからないものがあれば **フォルダ** を開き、**自動で探す** を押すか、自分でフォルダーを選択します。
3. 抽選に使う言語を選び、**すべてランダム化** を押します。各セクションではそのMODだけをランダマイズでき、キャラクターの **固定** を押すとその声を残せます。
4. ゲームを起動します。元の設定に戻すには **ランダムな声を削除** を使います。

Arsenal でメインMODを再配置または更新した場合は、その後に Randomizer を再実行してください。

## 🛡️ ソースとビルド

アプリはRustで書かれ、GitHub Actionsが本リポジトリからビルドします。ゲーム音声は含まれず、インストール済みMODを読み込んで patch ファイルを書き込みます。

**SHA-256 (Windows):** F50DA197CF269E440F7E3E4319F9098130CB5F82ED0B04BB3E03431DC8DD7E0B

**SHA-256 (Linux):** 792AD4EE9F58F47E3CEAD352DDA2AD10EC020BC6567D7B7557F6004135161872

[ソースコード](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/tree/main/src) · [ビルドワークフロー](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/blob/main/.github/workflows/build-randomizer.yml)
