<p align="center"><img src="assets/banner.png" alt="Helldivers International" width="900"></p>
<h1 align="center">Helldivers International Randomizer</h1>
<p align="center"><em>Aleatoriza la voz y el idioma de cada espacio de Helldiver. Herramienta complementaria del mod Helldivers International.</em></p>
<p align="center"><a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/latest/download/HelldiversInternational-Randomizer.exe"><img src="https://img.shields.io/badge/Download-Windows%20EXE-20804a?style=for-the-badge&logo=windows" alt="Download EXE"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/releases/download/v2.2.0/HelldiversInternational-Randomizer-Linux-2.2.0.zip"><img src="https://img.shields.io/badge/Download-Linux%20ZIP-20804a?style=for-the-badge&logo=linux&logoColor=white" alt="Download Linux ZIP"></a> <a href="https://github.com/IHanfoxI/helldivers-international-randomizer-windows/actions"><img src="https://img.shields.io/github/actions/workflow/status/IHanfoxI/helldivers-international-randomizer-windows/build-randomizer.yml?branch=main&style=for-the-badge&logo=githubactions&label=Build" alt="Build status"></a></p>

| [English](README.md) | [Español · ES](README.es.md) | [Español LATAM · MS](README.ms.md) | [日本語 · JP](README.jp.md) | [Deutsch · DE](README.de.md) | [Français · FR](README.fr.md) | [Italiano · IT](README.it.md) | [Português · BP](README.bp.md) | [简体中文 · CN](README.cn.md) | [Русский · RU](README.ru.md) | [한국어 · KO](README.ko.md) |

---

<p align="center"><img src="docs/screenshots/helldivers.png" alt="Helldivers International Randomizer" width="900"></p>

## 🎮 Qué hace

> **Mod necesario:** Esta aplicación complementaria no funciona por sí sola. Primero descarga e instala [Helldivers International desde Nexus Mods](https://www.nexusmods.com/helldivers2/mods/14183). Usa el archivo principal para los nueve idiomas del juego y el archivo **Fandubs** de esa página para las voces rusa o coreana. Selecciona la carpeta del mod instalado; si no usas Arsenal, extrae primero el archivo descargado. El Randomizer no incluye el mod ni su audio.

Asigna al azar tipo de voz e idioma a los cuatro espacios de voz de Helldiver y escribe archivos patch en la carpeta de datos de Helldivers 2. Admite los nueve idiomas del juego y, si están incluidos en el mod seleccionado, los fandubs ruso y coreano.

También puede randomizar los archivos **Ship & Air** y **Mission** de la misma página: cada personaje (Águila-1, Pelícano-1, Gavilán-1, tripulación, soldados SEAF, civiles) recibe un idioma al azar. Esas dos carpetas son opcionales. Los SEAF reciben un idioma por rol y género (líder de escuadra, médico, especialista, soldado) y los civiles uno por género; eso necesita el archivo Mission versión 11 o posterior.

## ✨ Funciones

- Una tarjeta para cada Helldiver, tripulante, aeronave y rol SEAF, con la bandera del idioma que le tocó.
- Encuentra solo el juego y tus mods, y te dice qué encontró y qué falta.
- Haz clic en una bandera para dejar ese idioma fuera del sorteo. Helldivers, Nave y Aire y Misión tienen cada uno su propia lista.
- ¿Te gustó una voz? Pulsa **Conservar** y se mantiene en el próximo sorteo.
- ¿Quieres un idioma en particular? Abre el menú de idioma de la tarjeta y elígelo tú. Queda conservado cuando randomizas.
- ¿No sabes cuál elegir? El botón de parlante toca una muestra de esa voz, sin cambiar nada.
- **Usar otra voz**: ponle a cualquier Helldiver la voz de otro, hombre o mujer, en el idioma que elijas. Sin pasar por Arsenal.
- **Redoblaje latino de fans** de Zalik02 (hecho con IA, dos voces femeninas), si tu archivo **Fandubs** es la versión 15 o posterior.
- **Random (mezcla)**: esa voz cambia de idioma de una línea a otra. Elígelo a mano o inclúyelo en el sorteo. Solo aparece en las voces para las que tu mod lo trae.
- **Quitar voces al azar** vuelve a lo que tenías en tu gestor de mods.
- También puedes sortear ingresando el código de estratagema con las flechas.
- Interfaz en 11 idiomas.

<table>
<tr><td width="50%" align="center"><img src="docs/screenshots/ship-air.png" alt="Nave y Aire"><br><b>Nave y Aire</b></td><td width="50%" align="center"><img src="docs/screenshots/mission.png" alt="Misión"><br><b>Misión</b></td></tr>
<tr><td width="50%" align="center"><img src="docs/screenshots/folders.png" alt="Carpetas"><br><b>Carpetas</b></td><td width="50%" align="center"><img src="docs/screenshots/languages.png" alt="Interfaz en 11 idiomas"><br><b>Interfaz en 11 idiomas</b></td></tr>
</table>

## 🚀 Instalar y usar

1. Descarga **HelldiversInternational-Randomizer.exe** con el botón de arriba. En Linux, descarga **HelldiversInternational-Randomizer-Linux-2.2.0.zip** y descomprímelo en una carpeta tuya.
2. Ábrelo. Busca solo el juego y tus mods; si falta algo, ve a **Carpetas** y pulsa **Buscar automáticamente** o elige la carpeta tú mismo.
3. Elige los idiomas del sorteo y pulsa **Randomizar todo**. En cada sección puedes sortear solo ese mod, o pulsar **Conservar** en un personaje para conservar su voz.
4. Abre el juego. Para volver a tu configuración original, usa **Quitar voces al azar**.

Si vuelves a desplegar o actualizar el mod principal desde Arsenal, ejecuta otra vez el Randomizer.

## 🛡️ Código y compilación

La aplicación está escrita en Rust y GitHub Actions la compila desde este repositorio. No incluye audio del juego: lee el mod instalado y escribe los archivos patch.

**SHA-256 (Windows):** F50DA197CF269E440F7E3E4319F9098130CB5F82ED0B04BB3E03431DC8DD7E0B

**SHA-256 (Linux):** 792AD4EE9F58F47E3CEAD352DDA2AD10EC020BC6567D7B7557F6004135161872

[Código fuente](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/tree/main/src) · [Workflow de compilación](https://github.com/IHanfoxI/helldivers-international-randomizer-windows/blob/main/.github/workflows/build-randomizer.yml)
