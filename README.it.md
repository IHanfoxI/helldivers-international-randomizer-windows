<p align="center"><img src="assets/banner.png" alt="Helldivers International" width="900"></p>
<h1 align="center">Helldivers International Randomizer</h1>
<p align="center"><em>Randomizza voce e lingua per ciascuno slot vocale degli Helldiver. Strumento complementare alla mod Helldivers International.</em></p>
<p align="center"><a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/latest/download/HelldiversInternational-Randomizer.exe"><img src="https://img.shields.io/badge/Download-Windows%20EXE-20804a?style=for-the-badge&logo=windows" alt="Download EXE"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/download/v2.2.0/HelldiversInternational-Randomizer-Linux-2.2.0.zip"><img src="https://img.shields.io/badge/Download-Linux%20ZIP-20804a?style=for-the-badge&logo=linux&logoColor=white" alt="Download Linux ZIP"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/actions"><img src="https://img.shields.io/github/actions/workflow/status/IHanfoxI/helldivers-international-randomizer-windows/build-randomizer.yml?branch=main&style=for-the-badge&logo=githubactions&label=Build" alt="Build status"></a></p>

| [English](README.md) | [Español · ES](README.es.md) | [Español LATAM · MS](README.ms.md) | [日本語 · JP](README.jp.md) | [Deutsch · DE](README.de.md) | [Français · FR](README.fr.md) | [Italiano · IT](README.it.md) | [Português · BP](README.bp.md) | [简体中文 · CN](README.cn.md) | [Русский · RU](README.ru.md) | [한국어 · KO](README.ko.md) |

---

<p align="center"><img src="docs/screenshots/helldivers.png" alt="Helldivers International Randomizer" width="900"></p>

## 🎮 Funzioni

> **Mod richiesto:** questa app complementare non funziona da sola. Scarica e installa prima [Helldivers International da Nexus Mods](https://www.nexusmods.com/helldivers2/mods/14183). Usa il file principale per le nove lingue del gioco e il file **Fandubs** della stessa pagina per le voci russa o coreana. Seleziona la cartella del mod installato; se non usi Arsenal, estrai prima l’archivio scaricato. Il Randomizer non include il mod né i suoi audio.

Assegna casualmente tipo di voce e lingua ai quattro slot vocali degli Helldiver e scrive file patch nella cartella dati di Helldivers 2. Supporta le nove lingue del gioco e, se incluse nella mod selezionata, le fandub russa e coreana.

Può anche randomizzare i file **Ship & Air** e **Mission** della stessa pagina: ogni personaggio (Eagle-1, Pelican-1, Buzzard, equipaggio, soldati SEAF, civili) riceve una lingua a caso. Queste due cartelle sono facoltative. I SEAF ricevono una lingua per ruolo e genere (caposquadra, medico, specialista, soldato) e i civili una per genere; serve il file Mission versione 11 o successiva.

## ✨ Caratteristiche

- Una scheda per ogni Helldiver, membro dell’equipaggio, velivolo e ruolo SEAF, con la bandiera della lingua ottenuta.
- Trova da solo il gioco e le mod, e ti dice che cosa ha trovato e che cosa manca.
- Fai clic su una bandiera per escludere quella lingua dal sorteggio. Helldivers, Nave e aria e Missione hanno ciascuno la propria lista.
- Ti piace una voce? Premi **Mantieni** e resta uguale al prossimo sorteggio.
- Vuoi una lingua precisa? Apri il menu della lingua sulla scheda e sceglila tu. Resta mantenuta quando sorteggi.
- Non sai quale scegliere? Il pulsante con l’altoparlante riproduce un esempio di quella voce, senza cambiare nulla.
- **Usa un'altra voce**: dai a qualsiasi Helldiver la voce di un altro, uomo o donna, nella lingua che scegli. Senza passare da Arsenal.
- **Fandub in spagnolo latinoamericano** di Zalik02 (fatto con l’IA, due voci femminili), se il tuo file **Fandubs** è alla versione 15 o successiva.
- **Casuale (misto)**: quella voce cambia lingua da una battuta all’altra. Sceglilo a mano o includilo nel sorteggio. Compare solo per le voci per cui la tua mod lo include.
- **Rimuovi le voci casuali** ripristina la configurazione del tuo gestore di mod.
- Puoi anche sorteggiare inserendo il codice dello stratagemma con le frecce.
- Interfaccia in 11 lingue.

<table>
<tr><td width="50%" align="center"><img src="docs/screenshots/ship-air.png" alt="Nave e aria"><br><b>Nave e aria</b></td><td width="50%" align="center"><img src="docs/screenshots/mission.png" alt="Missione"><br><b>Missione</b></td></tr>
<tr><td width="50%" align="center"><img src="docs/screenshots/folders.png" alt="Cartelle"><br><b>Cartelle</b></td><td width="50%" align="center"><img src="docs/screenshots/languages.png" alt="Interfaccia in 11 lingue"><br><b>Interfaccia in 11 lingue</b></td></tr>
</table>

## 🚀 Installazione e uso

1. Scarica **HelldiversInternational-Randomizer.exe** con il pulsante qui sopra. Su Linux, scarica **HelldiversInternational-Randomizer-Linux-2.2.0.zip** ed estrailo in una tua cartella.
2. Aprilo. Cerca da solo il gioco e le mod; se manca qualcosa, vai in **Cartelle** e premi **Cerca automaticamente** oppure scegli tu la cartella.
3. Scegli le lingue del sorteggio e premi **Sorteggia tutto**. In ogni sezione puoi sorteggiare solo quella mod, o premere **Mantieni** su un personaggio per tenere la sua voce.
4. Avvia il gioco. Per tornare alla configurazione originale, usa **Rimuovi le voci casuali**.

Se ridistribuisci o aggiorni la mod principale in Arsenal, esegui di nuovo il Randomizer.

## 🛡️ Codice sorgente e build

L’app è scritta in Rust e viene compilata da GitHub Actions a partire da questo repository. Non contiene audio del gioco: legge la mod installata e scrive i file patch.

**SHA-256 (Windows):** F50DA197CF269E440F7E3E4319F9098130CB5F82ED0B04BB3E03431DC8DD7E0B

**SHA-256 (Linux):** 792AD4EE9F58F47E3CEAD352DDA2AD10EC020BC6567D7B7557F6004135161872

[Codice sorgente](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/tree/main/src) · [Workflow di build](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/blob/main/.github/workflows/build-randomizer.yml)
