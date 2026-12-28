<p align="center"><img src="assets/banner.png" alt="Helldivers International" width="900"></p>
<h1 align="center">Helldivers International Randomizer</h1>
<p align="center"><em>Sorteie voz e idioma para cada espaço vocal dos Helldivers. Ferramenta complementar ao mod Helldivers International.</em></p>
<p align="center"><a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/latest/download/HelldiversInternational-Randomizer.exe"><img src="https://img.shields.io/badge/Download-Windows%20EXE-20804a?style=for-the-badge&logo=windows" alt="Download EXE"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/download/v2.2.0/HelldiversInternational-Randomizer-Linux-2.2.0.zip"><img src="https://img.shields.io/badge/Download-Linux%20ZIP-20804a?style=for-the-badge&logo=linux&logoColor=white" alt="Download Linux ZIP"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/actions"><img src="https://img.shields.io/github/actions/workflow/status/IHanfoxI/helldivers-international-randomizer-windows/build-randomizer.yml?branch=main&style=for-the-badge&logo=githubactions&label=Build" alt="Build status"></a></p>

| [English](README.md) | [Español · ES](README.es.md) | [Español LATAM · MS](README.ms.md) | [日本語 · JP](README.jp.md) | [Deutsch · DE](README.de.md) | [Français · FR](README.fr.md) | [Italiano · IT](README.it.md) | [Português · BP](README.bp.md) | [简体中文 · CN](README.cn.md) | [Русский · RU](README.ru.md) | [한국어 · KO](README.ko.md) |

---

<p align="center"><img src="docs/screenshots/helldivers.png" alt="Helldivers International Randomizer" width="900"></p>

## 🎮 O que faz

> **Mod necessário:** este aplicativo complementar não funciona sozinho. Primeiro, baixe e instale [Helldivers International no Nexus Mods](https://www.nexusmods.com/helldivers2/mods/14183). Use o arquivo principal para os nove idiomas do jogo e o arquivo **Fandubs** da mesma página para as vozes em russo ou coreano. Selecione a pasta do mod instalado; se não usar o Arsenal, extraia primeiro o arquivo baixado. O Randomizer não inclui o mod nem os áudios.

Sorteia tipo de voz e idioma para os quatro espaços vocais dos Helldivers e grava arquivos patch na pasta de dados de Helldivers 2. Aceita os nove idiomas do jogo e, quando incluídos no mod selecionado, os fandubs em russo e coreano.

Também pode randomizar os arquivos **Ship & Air** e **Mission** da mesma página: cada personagem (Eagle-1, Pelican-1, Buzzard, tripulação, soldados SEAF, civis) recebe um idioma aleatório. Essas duas pastas são opcionais. Os SEAF recebem um idioma por função e gênero (líder de esquadrão, médico, especialista, soldado) e os civis um por gênero; isso exige o arquivo Mission versão 11 ou mais recente.

## ✨ Recursos

- Um cartão para cada Helldiver, tripulante, aeronave e função SEAF, com a bandeira do idioma sorteado.
- Encontra sozinho o jogo e os seus mods, e mostra o que encontrou e o que falta.
- Clique em uma bandeira para tirar aquele idioma do sorteio. Helldivers, Nave e ar e Missão têm cada um a sua própria lista.
- Gostou de uma voz? Clique em **Manter** e ela continua igual no próximo sorteio.
- Quer um idioma específico? Abra o menu de idioma do cartão e escolha você mesmo. Ele fica mantido quando você sorteia.
- Não sabe qual escolher? O botão de alto-falante toca uma amostra daquela voz, sem mudar nada.
- **Usar outra voz**: dê a qualquer Helldiver a voz de outro, homem ou mulher, no idioma que você escolher. Sem passar pelo Arsenal.
- **Fandub em espanhol latino-americano** de Zalik02 (feito com IA, duas vozes femininas), se o seu arquivo **Fandubs** for a versão 15 ou posterior.
- **Aleatório (misto)**: essa voz muda de idioma de uma fala para outra. Escolha à mão ou inclua no sorteio. Só aparece nas vozes para as quais o seu mod o inclui.
- **Remover vozes aleatórias** restaura a configuração do seu gerenciador de mods.
- Você também pode sortear digitando o código do estratagema com as setas.
- Interface em 11 idiomas.

<table>
<tr><td width="50%" align="center"><img src="docs/screenshots/ship-air.png" alt="Nave e ar"><br><b>Nave e ar</b></td><td width="50%" align="center"><img src="docs/screenshots/mission.png" alt="Missão"><br><b>Missão</b></td></tr>
<tr><td width="50%" align="center"><img src="docs/screenshots/folders.png" alt="Pastas"><br><b>Pastas</b></td><td width="50%" align="center"><img src="docs/screenshots/languages.png" alt="Interface em 11 idiomas"><br><b>Interface em 11 idiomas</b></td></tr>
</table>

## 🚀 Instalação e uso

1. Baixe **HelldiversInternational-Randomizer.exe** pelo botão acima. No Linux, baixe **HelldiversInternational-Randomizer-Linux-2.2.0.zip** e extraia em uma pasta sua.
2. Abra o aplicativo. Ele procura sozinho o jogo e os seus mods; se faltar algo, vá em **Pastas** e clique em **Procurar automaticamente** ou escolha a pasta você mesmo.
3. Escolha os idiomas do sorteio e clique em **Sortear tudo**. Em cada seção você pode sortear só aquele mod, ou clicar em **Manter** em um personagem para manter a voz dele.
4. Abra o jogo. Para voltar à configuração original, use **Remover vozes aleatórias**.

Se atualizar ou implantar novamente o mod principal pelo Arsenal, execute o Randomizer depois.

## 🛡️ Código-fonte e build

O aplicativo é escrito em Rust e compilado pelo GitHub Actions a partir deste repositório. Não inclui áudio do jogo: ele lê o mod instalado e grava os arquivos patch.

**SHA-256 (Windows):** F50DA197CF269E440F7E3E4319F9098130CB5F82ED0B04BB3E03431DC8DD7E0B

**SHA-256 (Linux):** 792AD4EE9F58F47E3CEAD352DDA2AD10EC020BC6567D7B7557F6004135161872

[Código-fonte](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/tree/main/src) · [Workflow de build](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/blob/main/.github/workflows/build-randomizer.yml)
