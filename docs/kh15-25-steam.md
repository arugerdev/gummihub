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

| Mod                                             | Resultado                                                                                                          |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Archivos completos del juego                    | Se instalan. Se reconocen por la carpeta con el código del juego o por las carpetas propias del juego              |
| Scripts de Lua                                  | Se instalan. Piden permiso antes de activarse, porque son código                                                   |
| Mods de OpenKH, con `mod.yml`                   | Se instalan. Pueden traer archivos completos, scripts y cambios dentro de archivos del juego                       |
| Mods que cambian partes de un archivo del juego | Se [combinan](#mods-que-combinan-cambios) con el original si GummiHub conoce el tipo de cambio. Si no, se rechazan |
| DLL y programas                                 | Se rechazan, salvo Panacea y LuaBackend                                                                            |

En un `mod.yml` se omite lo que es para otro juego, para la versión de consola o para elegir uno a uno en una colección, que OpenKH deja desactivado. Si un solo cambio es de un tipo que no se conoce, o falta un archivo que necesita, se rechaza el mod entero, porque a medias podría cerrar el juego.

En Kingdom Hearts casi todo está fuera de carpetas, así que un mod sin descripción también se reconoce por los tipos de archivo que solo tiene ese juego, como `.mdls` o `.ard`.

## Mods que combinan cambios

Muchos mods de Kingdom Hearts II no traen el archivo entero, sino lo que cambia en él. Así dos mods pueden tocar el mismo archivo. Al jugar, GummiHub lee el original de los paquetes del juego, sin modificarlos, aplica los cambios y pone el resultado en su carpeta. Lo hace `crates/mixing`, a partir de los formatos que ha documentado [OpenKH](https://openkh.dev).

| Cambio                    | En `mod.yml`                               | Se combina                                                                                                                             |
| ------------------------- | ------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------- |
| Piezas de un archivo      | `binarc`                                   | Sí                                                                                                                                     |
| Textos                    | `kh2msg`                                   | Sí, salvo en japonés y turco                                                                                                           |
| Tablas de datos           | `listpatch`                                | `atkp`, `bons`, `cmd`, `enmp`, `fmlv`, `item`, `lvup`, `magc`, `objentry`, `plrp`, `przt`, `sklt` y `trsr`. Las demás, como `shop`, no |
| Otro archivo del juego    | `copy` interno                             | Sí                                                                                                                                     |
| Zonas, enemigos y guiones | `areadatascript`, `spawnpoint`, `bdscript` | No                                                                                                                                     |
| Imágenes                  | `imd`, `imgd`, `fac`                       | No                                                                                                                                     |

Los cambios se aplican de abajo arriba según el orden del perfil. Si dos mods cambian lo mismo, como una fila de una tabla, vale lo del que está más arriba. Un mod que trae el archivo completo borra lo que habían cambiado los de debajo.

- Lo que un mod cambia en un archivo que el juego no tiene, como el de otro idioma, se omite. Si no existe ninguno, GummiHub avisa y no cambia nada.
- El nombre del archivo tiene que llevar las mismas mayúsculas que en el juego, porque los paquetes no guardan los nombres.
- Las imágenes mejoradas que acompañan a un archivo del juego no se leen ni se cambian.

Se ha comprobado con los paquetes de Steam: 13 tablas se leen y se escriben sin cambiar un byte, y se aplican los cambios de 17 de los 21 mods publicados que se han mirado. Uno de esos 17 se rechaza igualmente, porque trae una DLL. Falta verlo dentro del juego.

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

Todo se retira al jugar sin mods. Si dos mods traen el mismo archivo completo, gana el que está más arriba en el perfil.

Los dos programas se descargan al pulsar un botón en la página del perfil, nunca solos: siempre las mismas versiones, comprobadas con su huella. También se pueden importar a mano.

## Lanzamiento

Al darle a jugar, Steam abre el menú de la colección. GummiHub se lo salta, con mods y sin ellos: inicia el programa del juego elegido desde su carpeta, con `SteamAppId` y `SteamGameId` en su entorno. Es la forma que prevé `steam_api64.dll` para que el juego no pida a Steam que lo vuelva a abrir. No se escribe nada en la carpeta ni se toca ninguna protección: el juego sigue necesitando Steam abierto con la cuenta que lo tiene.

Si Steam está cerrado, GummiHub lo abre y espera hasta 45 segundos a que inicie la sesión. Si no lo consigue, pide a Steam que abra la colección, como antes. En ese caso, con mods, añade `quick_launch` a los ajustes de Panacea para que pase del menú al juego; sin mods aparece el menú.

> Falta comprobarlo con los juegos: que Steam cuente el tiempo jugado, muestre su panel y sincronice la nube al abrirlos así.

## Partidas

Todos los juegos de la colección guardan en la misma carpeta de cuenta. GummiHub solo copia y restaura los archivos que empiezan como dice la tabla del principio. Esos nombres están en los programas que instala Steam.

## Lo que falta

- Probarlo dentro de cada juego, con y sin mods.
- Compartir entre los cuatro la descarga de Panacea y LuaBackend: ahora cada biblioteca pide la suya.
- La red, los amigos y GummiForge: siguen siendo solo para Kingdom Hearts III, y GummiHub no los muestra con estos juegos.
