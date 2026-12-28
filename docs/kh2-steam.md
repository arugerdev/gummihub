[English](en/kh2-steam.md) · **Español**

# Kingdom Hearts II en Steam

Steam lo vende dentro de «KINGDOM HEARTS -HD 1.5+2.5 ReMIX-» (aplicación 2552430). El adaptador es `crates/games/src/kh2.rs` y el reconocimiento de mods, `crates/contents/src/openkh.rs`.

> **No se ha probado dentro del juego.** Lo que sigue sale del código de OpenKH y LuaBackend y de pruebas con archivos inventados.

## Qué se acepta

| Mod                                             | Resultado                                                                           |
| ----------------------------------------------- | ----------------------------------------------------------------------------------- |
| Archivos completos del juego                    | Se instalan. Se reconocen por la carpeta `kh2` o por las carpetas propias del juego |
| Scripts de Lua                                  | Se instalan. Piden permiso antes de activarse, porque son código                    |
| Mods de OpenKH, con `mod.yml`                   | Se instalan si solo copian archivos completos o scripts                             |
| Mods que cambian partes de un archivo del juego | **Se rechazan.** Hay que combinarlos con el original, y GummiHub todavía no lo hace |
| DLL y programas                                 | Se rechazan, salvo Panacea y LuaBackend                                             |

En un `mod.yml` se omite lo que es para otro juego, para la versión de consola o para elegir uno a uno en una colección, que OpenKH deja desactivado. Si un solo archivo necesita combinarse, se rechaza el mod entero, porque a medias podría cerrar el juego.

## Cómo se cargan

GummiHub no cambia los archivos del juego. [Panacea](https://github.com/OpenKH/OpenKh), de OpenKH, lee los de los mods en lugar de los originales, y [LuaBackend](https://github.com/Sirius902/LuaBackend) ejecuta los scripts.

| En la carpeta del juego                    | Qué es                                               |
| ------------------------------------------ | ---------------------------------------------------- |
| `GummiHub\kh2`                             | Los archivos de los mods, y sus scripts en `scripts` |
| `DBGHELP.dll`, `dependencies`              | Panacea y lo que necesita para el sonido             |
| `LuaBackend.dll`                           | LuaBackend. Lo inicia Panacea                        |
| `panacea_settings.txt` y `LuaBackend.toml` | Dónde están los mods. Los escribe GummiHub           |

Todo se retira al jugar sin mods. Si dos mods traen el mismo archivo, gana el que está más arriba en el perfil.

Los dos programas se descargan al pulsar un botón en la página del perfil, nunca solos: siempre las mismas versiones, comprobadas con su huella. También se pueden importar a mano.

## Lanzamiento

Steam abre el menú de la colección. Con mods, GummiHub añade `quick_launch=kh2` a los ajustes de Panacea justo antes de abrir, y Panacea pasa directamente al juego y borra la línea. Sin mods no hay nada que lo haga y aparece el menú.

## Partidas

Todos los juegos de la colección guardan en la misma carpeta de cuenta. GummiHub solo copia y restaura los archivos que empiezan por `KHII`. El nombre se ha visto en partidas de Epic; falta confirmarlo en Steam.

## Lo que falta

- Probarlo dentro del juego, con y sin mods.
- La red, los amigos y GummiForge: siguen siendo solo para Kingdom Hearts III, y GummiHub no los muestra con este juego.
- Los mods que combinan cambios.
