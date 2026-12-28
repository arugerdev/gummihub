<div align="center">

<img src="assets/brand/banner-es.webp" alt="GummiHub. Tus mods, perfiles y partidas de Kingdom Hearts, en un solo sitio." width="100%">

[English](README.md) · **Español**

[![CI](https://github.com/arugerdev/gummihub/actions/workflows/ci.yml/badge.svg)](https://github.com/arugerdev/gummihub/actions/workflows/ci.yml)
[![Licencia: GPL-3.0](https://img.shields.io/badge/licencia-GPL--3.0-27b4ff)](LICENSE)
![Windows 10 y 11](https://img.shields.io/badge/Windows-10%20y%2011-1c62e8)
![Estado: beta pública](https://img.shields.io/badge/estado-beta%20p%C3%BAblica-ffae12)

[Qué hace](#qué-hace) · [Estado](#estado) · [Hoja de ruta](#hoja-de-ruta) · [Compilar](#compilar-en-windows) · [Documentación](#documentación) · [Contribuir](CONTRIBUTING.es.md)

</div>

GummiHub es un launcher y gestor de mods de código abierto para Kingdom Hearts en Windows. Guarda tus mods, los combina en perfiles e inicia el juego de Steam con los que elijas. Quita del juego lo que puso y hace una copia de tus partidas antes de jugar con mods.

Funciona con las versiones de Steam. **Kingdom Hearts III + Re Mind** es el más probado. Desde la 0.2.0 admite además, **de forma experimental**:

- De [HD 1.5+2.5 ReMIX](docs/kh15-25-steam.md): Kingdom Hearts, Re:Chain of Memories, Kingdom Hearts II y Birth by Sleep.
- De [HD 2.8 Final Chapter Prologue](docs/kh28-steam.md): Dream Drop Distance y 0.2 Birth by Sleep.

La red de la comunidad y GummiForge son, por ahora, solo para Kingdom Hearts III.

> [!IMPORTANT]
> **GummiHub es una beta.** [Descárgalo](https://gummihub.aruger.dev/es) desde su web. Se ha probado en un equipo, y con un mod dentro del juego. Guarda tu propia copia de tus partidas y consulta el [estado](#estado) antes de usarlo.

## Así es

<img src="assets/screenshots/profiles-es.webp" alt="Mis perfiles: cuatro perfiles con portada, número de mods y botón Jugar" width="100%">

| Un perfil                                                                                                               | Crear mods                                                                                                          |
| ----------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| <img src="assets/screenshots/profile-es.webp" alt="Un perfil con su tabla de mods, versiones y prioridad" width="100%"> | <img src="assets/screenshots/create-es.webp" alt="GummiForge: comprobar, simular y empaquetar un mod" width="100%"> |
| Activa mods, cambia su prioridad y mira cuáles comparten archivos.                                                      | Busca errores y conflictos, simula la instalación y crea el paquete.                                                |

<sub>Capturas de la versión 0.1, con un juego simulado y mods inventados.</sub>

## Qué hace

|     | Función                  | Qué hace                                                                                                                                                   |
| --- | ------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 🎮  | **Jugar con o sin mods** | Encuentra el juego, prepara el perfil y lo inicia. [Cómo](docs/kh3-steam.md)                                                                               |
| 🧩  | **Biblioteca de mods**   | PAK, ZIP, scripts Lua, mods en C++ y el cargador UE4SS, con sus versiones y dependencias. [Cómo](docs/mods.md)                                             |
| 🗂️  | **Perfiles**             | Cada uno con sus propios mods y versiones, con prioridad, comparación y vuelta a un estado anterior. Se comparten en un archivo. [Cómo](docs/gummipack.md) |
| ↩️  | **Cambios reversibles**  | Anota cada archivo que pone en el juego. Si algo se corta a medias, lo recupera al volver a abrir. [Cómo](docs/despliegue.md)                              |
| 💾  | **Copias de partidas**   | Copia tus partidas antes de jugar con mods y avisa antes de sustituir una más reciente. [Cómo](docs/partidas.md)                                           |
| ⬇️  | **Descargas**            | Trae los mods revisados de la red, comprueba cada archivo y continúa las descargas cortadas. [Cómo](docs/descargas.md)                                     |
| 🔨  | **GummiForge**           | Comprueba y empaqueta tus propios mods, desde la aplicación o la terminal. [Cómo](docs/gummiforge.md)                                                      |
| 🌐  | **Comunidad y nube**     | Perfiles, capturas y retos con revisión previa, y los mismos perfiles en varios equipos. [Cómo](docs/gumminet.md)                                          |

La interfaz está en español e inglés, con temas claro y oscuro, texto más grande y manejo con teclado.

## Estado

| Parte                                                | Situación                                                                         |
| ---------------------------------------------------- | --------------------------------------------------------------------------------- |
| Detectar KH3 en Steam                                | Probado con el juego real                                                         |
| Los otros seis juegos                                | Experimental: probados con archivos simulados, sin mods dentro del juego          |
| Biblioteca, perfiles, descargas, copias y GummiForge | Hecho y probado con archivos simulados                                            |
| Que los mods funcionen **dentro del juego**          | Probado con un mod PAK. Sin probar los mods con código ni el orden entre dos mods |
| Red de la comunidad                                  | Abierta desde el 2026-12-27. Con pocos mods                                       |
| Instalador                                           | Publicado como beta, sin firmar: Windows puede avisar al abrirlo                  |

El [plan](docs/plan.md) detalla qué se ha comprobado, cómo y con qué resultado.

> [!CAUTION]
> Que GummiHub acepte un mod no significa que sea seguro. Los mods con código (Lua, C++) pueden hacer en tu equipo lo mismo que cualquier programa. Instala solo los de quien te fíes.

## Hoja de ruta

- [x] Detectar el juego, iniciarlo y deshacer los cambios
- [x] Mods, perfiles, perfiles compartidos y copias de partidas
- [x] GummiForge, para quien hace mods
- [x] Descargas desde GitHub y catálogos
- [x] Comunidad y nube, con su servidor
- [x] Servidor de la red oficial
- [x] Mods en la red: envío, cuarentena y revisión antes de publicarse
- [x] **Explorar e instalar con un clic**: actualizaciones y perfiles completos con un código
- [x] **Una sola red ya configurada**, sin escribir direcciones, y una web para descargar GummiHub
- [x] **Beta pública**
- [ ] Versión 1.0

No hay fechas. El diseño de la red está en [la red oficial](docs/red-oficial.md). El multijugador queda fuera de la versión 1.0.

## Compilar en Windows

Necesitas Windows 10 u 11 de 64 bits y:

- [Rust](https://rustup.rs), con la versión estable para MSVC (primer comando de abajo).
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con «Desarrollo para el escritorio con C++».
- [Node.js](https://nodejs.org) 22.12 o posterior y [pnpm](https://pnpm.io/installation) 12.
- WebView2, incluido en Windows 11.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal -c rustfmt -c clippy
pnpm install
pnpm dev
```

La primera compilación tarda varios minutos. Para generar el ejecutable y el instalador, sin firmar, en `target\release`:

```powershell
pnpm build
```

<details>
<summary><b>Probar sin tocar tus ajustes ni tus partidas</b></summary>

Define otra carpeta de datos antes de arrancar:

```powershell
$env:GUMMIHUB_DATA_DIR = "$env:TEMP\gummihub-dev"
```

Y otra carpeta de documentos. Para usar un servidor de prueba en vez de la red, mira [GummiNet](docs/gumminet.md#probar-un-servidor-en-tu-equipo):

```powershell
$env:GUMMIHUB_DOCUMENTS_DIR = "$env:TEMP\gummihub-documentos"
```

</details>

## Comprobaciones

```powershell
pnpm check
pnpm format:check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Las pruebas del servidor necesitan un PostgreSQL vacío y no se ejecutan sin pedirlas:

```powershell
$env:GUMMINET_TEST_DATABASE = "postgres://usuario:clave@127.0.0.1:5432/base"
cargo test -p gumminet -- --include-ignored
```

## Cómo está hecho

La lógica está en Rust. La interfaz solo pide acciones y muestra resultados: no toca archivos ni ejecuta comandos.

```mermaid
flowchart LR
  UI["Interfaz<br>React y TypeScript"] --> APP["Aplicación<br>Tauri 2"]
  CLI["gummiforge<br>terminal"] --> FORGE
  APP --> LIB["Biblioteca<br>y perfiles"]
  APP --> DEP["Despliegue<br>reversible"]
  APP --> SAVES["Copias<br>de partidas"]
  APP --> FORGE["GummiForge"]
  APP --> PROV["Orígenes<br>y descargas"]
  DEP --> GAME[("Carpeta<br>del juego")]
  PROV --> NET["GummiNet<br>servidor"]
  NET --> DB[("PostgreSQL<br>y archivos")]
```

<details>
<summary><b>Carpetas del proyecto</b></summary>

| Carpeta                  | Contenido                                                 |
| ------------------------ | --------------------------------------------------------- |
| `crates/gummi-core`      | Modelo y reglas. Sin interfaz, base de datos ni Windows.  |
| `crates/games`           | Steam y adaptador de Kingdom Hearts III.                  |
| `crates/community`       | Lo que se dicen la aplicación y el servidor de comunidad. |
| `crates/contents`        | Mira qué hay dentro de un mod. Lo usan los dos.           |
| `crates/deployment`      | Cambios reversibles, bloqueo y recuperación.              |
| `crates/library`         | Biblioteca de mods y perfiles.                            |
| `crates/mixing`          | Combina cambios con los archivos originales del juego.    |
| `crates/forge`           | Comprueba, empaqueta y prueba los mods de un autor.       |
| `crates/packages`        | Formato de los perfiles compartidos.                      |
| `crates/providers`       | Orígenes de mods y cola de descargas.                     |
| `crates/saves`           | Copias de partidas.                                       |
| `crates/storage`         | Ajustes, catálogo y diario de cambios en SQLite.          |
| `apps/forge`             | GummiForge para la terminal.                              |
| `apps/server`            | GummiNet, el servidor de comunidad.                       |
| `apps/vercel`            | El mismo servidor, para Vercel.                           |
| `apps/desktop`           | Interfaz en React y TypeScript.                           |
| `apps/desktop/src-tauri` | Ventana y comandos que usa la interfaz.                   |
| `assets`                 | Logotipo, imágenes y capturas.                            |

</details>

**Qué pone en la carpeta del juego:** `.gummihub`, su carpeta de trabajo; `~GummiHub`, con los PAK; y, si usas UE4SS, `ue4ss` y `dwmapi.dll` junto al ejecutable.

## Documentación

| Para jugar                                | Para crear mods                             | Para desarrollar                                 |
| ----------------------------------------- | ------------------------------------------- | ------------------------------------------------ |
| [Mods y perfiles](docs/mods.md)           | [GummiForge](docs/gummiforge.md)            | [Decisiones](docs/decisiones.md)                 |
| [Mods con código](docs/codigo.md)         | [Descripción de un mod](docs/manifiesto.md) | [Plan y comprobaciones](docs/plan.md)            |
| [Perfiles compartidos](docs/gummipack.md) | [Catálogos](docs/catalogo.md)               | [Despliegue reversible](docs/despliegue.md)      |
| [Copias de partidas](docs/partidas.md)    |                                             | [KH3 en Steam](docs/kh3-steam.md)                |
| [Orígenes y descargas](docs/descargas.md) |                                             | [La red oficial](docs/red-oficial.md)            |
| [Comunidad](docs/gumminet.md)             |                                             | [Poner en marcha la red](docs/despliegue-red.md) |
| [Nube](docs/gummicloud.md)                |                                             | [Encargo original](docs/encargo.md)              |
|                                           |                                             | [Publicar una versión](docs/lanzamiento.md)      |

## Contribuir

Los errores, las ideas y el código son bienvenidos: empieza por la [guía](CONTRIBUTING.es.md) y el [código de conducta](CODE_OF_CONDUCT.es.md). Si encuentras un fallo de seguridad, [avisa en privado](SECURITY.es.md).

## Licencia

[GPL-3.0](LICENSE). Puedes usarlo, estudiarlo y cambiarlo. Si repartes una versión modificada, publica también su código.

GummiHub es un proyecto de aficionados. **No tiene relación con Square Enix, Disney ni Valve**, y no incluye material de sus juegos. Kingdom Hearts es una marca de sus propietarios.
