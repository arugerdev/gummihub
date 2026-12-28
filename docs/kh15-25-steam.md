[English](en/kh15-25-steam.md) · **Español**

# Kingdom Hearts 1.5+2.5 en Steam

«KINGDOM HEARTS -HD 1.5+2.5 ReMIX-» (aplicación 2552430) trae cuatro juegos que se pueden jugar. GummiHub los trata por separado, cada uno con su biblioteca, sus perfiles y sus copias de partidas. El adaptador es `crates/games/src/collection.rs` y el reconocimiento de mods, `crates/contents/src/openkh.rs`.

| Juego                | Código  | Partidas  |
| -------------------- | ------- | --------- |
| Kingdom Hearts       | `kh1`   | `KHFM_WW` |
| Re:Chain of Memories | `recom` | `KHReCoM` |
| Kingdom Hearts II    | `kh2`   | `KHII`    |
| Birth by Sleep       | `bbs`   | `KHBbSFM` |

358/2 Days y Re:coded son solo vídeo y no tienen mods aquí.

> **No se ha probado dentro de ninguno de los cuatro.** Lo que sigue sale del código de OpenKH y LuaBackend, de los nombres que hay en los archivos de Steam y de pruebas con archivos inventados.

## Qué se acepta

| Mod                                             | Resultado                                                                                             |
| ----------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| Archivos completos del juego                    | Se instalan. Se reconocen por la carpeta con el código del juego o por las carpetas propias del juego |
| Scripts de Lua                                  | Se instalan. Piden permiso antes de activarse, porque son código                                      |
| Mods de OpenKH, con `mod.yml`                   | Se instalan si solo copian archivos completos o scripts                                               |
| Mods que cambian partes de un archivo del juego | **Se rechazan.** Hay que combinarlos con el original, y GummiHub todavía no lo hace                   |
| DLL y programas                                 | Se rechazan, salvo Panacea y LuaBackend                                                               |

En un `mod.yml` se omite lo que es para otro juego, para la versión de consola o para elegir uno a uno en una colección, que OpenKH deja desactivado. Si un solo archivo necesita combinarse, se rechaza el mod entero, porque a medias podría cerrar el juego.

En Kingdom Hearts casi todo está fuera de carpetas, así que un mod sin descripción también se reconoce por los tipos de archivo que solo tiene ese juego, como `.mdls` o `.ard`.

## Una carpeta para los cuatro

Los cuatro juegos están en la misma carpeta, y solo uno puede tener sus mods puestos. Al jugar a otro, GummiHub retira los del anterior, que siguen en su biblioteca, y lo avisa en Inicio. Mientras cualquiera de ellos o Theater está abierto, no cambia nada en la carpeta ni restaura partidas.

## Cómo se cargan

GummiHub no cambia los archivos del juego. [Panacea](https://github.com/OpenKH/OpenKh), de OpenKH, lee los de los mods en lugar de los originales, y [LuaBackend](https://github.com/Sirius902/LuaBackend) ejecuta los scripts.

| En la carpeta del juego                    | Qué es                                               |
| ------------------------------------------ | ---------------------------------------------------- |
| `GummiHub\<código>`                        | Los archivos de los mods, y sus scripts en `scripts` |
| `DBGHELP.dll`, `dependencies`              | Panacea y lo que necesita para el sonido             |
| `LuaBackend.dll`                           | LuaBackend. Lo inicia Panacea                        |
| `panacea_settings.txt` y `LuaBackend.toml` | Dónde están los mods. Los escribe GummiHub           |

Todo se retira al jugar sin mods. Si dos mods traen el mismo archivo, gana el que está más arriba en el perfil.

Los dos programas se descargan al pulsar un botón en la página del perfil, nunca solos: siempre las mismas versiones, comprobadas con su huella. También se pueden importar a mano.

## Lanzamiento

Steam abre el menú de la colección. Con mods, GummiHub añade `quick_launch` con el juego a los ajustes de Panacea justo antes de abrir, y Panacea pasa directamente al juego y borra la línea. Sin mods no hay nada que lo haga y aparece el menú.

## Partidas

Todos los juegos de la colección guardan en la misma carpeta de cuenta. GummiHub solo copia y restaura los archivos que empiezan como dice la tabla del principio. Esos nombres están en los programas que instala Steam.

## Lo que falta

- Probarlo dentro de cada juego, con y sin mods.
- Compartir entre los cuatro la descarga de Panacea y LuaBackend: ahora cada biblioteca pide la suya.
- La red, los amigos y GummiForge: siguen siendo solo para Kingdom Hearts III, y GummiHub no los muestra con estos juegos.
- Los mods que combinan cambios.
