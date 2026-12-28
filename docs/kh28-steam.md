[English](en/kh28-steam.md) · **Español**

# Kingdom Hearts 2.8 en Steam

«KINGDOM HEARTS HD 2.8 Final Chapter Prologue» (aplicación 2552440) trae dos juegos que se pueden jugar, hechos de forma muy distinta. Back Cover es solo vídeo y no tiene mods aquí.

| Juego               | Código | Partidas   | Mods                      | Adaptador                        |
| ------------------- | ------ | ---------- | ------------------------- | -------------------------------- |
| Dream Drop Distance | `kh3d` | `KH3D`     | Archivos completos y Lua  | `crates/games/src/collection.rs` |
| 0.2 Birth by Sleep  | `kh02` | `KH0.2BbS` | PAK de Unreal, sin código | `crates/games/src/kh02.rs`       |

> **No se ha probado con el juego.** Al escribir esto no había ninguna instalación de la colección a mano. Lo que sigue sale de proyectos públicos y de pruebas con archivos inventados.

## Dream Drop Distance

Funciona como [los juegos de 1.5+2.5](kh15-25-steam.md): acepta los mismos mods, los cargan Panacea y LuaBackend y, con mods, se abre directamente. Las carpetas que se reconocen salen de la lista de nombres de OpenKH.

## 0.2 Birth by Sleep

Usa Unreal, como Kingdom Hearts III. GummiHub pone los PAK en `KINGDOM HEARTS 0.2 Birth by Sleep\Content\Paks\~GummiHub`, y el orden del perfil decide cuál gana. No hace falta ningún programa.

- **Sin mods con código.** UE4SS necesita ajustes para cada juego y no publica ninguno para este. Hay un proyecto que usa una versión modificada, pero no se ha comprobado aquí. GummiHub rechaza un archivo que traiga scripts, DLL o UE4SS, aunque también tenga un PAK.
- **Se abre desde el menú.** Steam muestra el de la colección y hay que elegir 0.2, también con mods.
- **PAK de otro juego.** Uno de Kingdom Hearts III no cambia nada aquí. GummiHub lo avisa.

## Una carpeta para los dos

Solo uno puede tener sus mods puestos. Al jugar a uno, GummiHub retira los del otro, que siguen en su biblioteca. Con cualquiera de los dos abierto no cambia nada en la carpeta.

## Lo que no está confirmado

- **El nombre de la partida de Dream Drop Distance en Steam.** El que se conoce, `KH3DHD.png`, es de la versión de Epic. Si en Steam fuera otro, GummiHub no encontraría partidas y abriría el juego sin copiarlas ni avisar. Hay que comprobarlo antes de publicar esto.
- **Los nombres de los PAK originales de 0.2.** Se da por original todo el que está en `Paks` y lleva `-WindowsNoEditor` en el nombre, así que un mod llamado igual en esa carpeta pasaría inadvertido.
- **La versión de PAK que lee 0.2.** Se aceptan las mismas que en Kingdom Hearts III.
- **Los archivos que trae junto al ejecutable.** GummiHub solo avisa de los nombres que suelen usar los cargadores.

## De dónde sale

- [OpenKH](https://github.com/OpenKH/OpenKh): carpeta, arranque directo y nombres de Dream Drop Distance.
- [LuaBackend](https://github.com/Sirius902/LuaBackend): ejecutable y carpeta de documentos.
- [PCGamingWiki](https://www.pcgamingwiki.com/wiki/Kingdom_Hearts_HD_2.8_Final_Chapter_Prologue): carpeta de las partidas en Steam y ejecutable de 0.2.
- [KH02-Archipelago](https://github.com/ibidy9/KH02-Archipelago) y [02-GoA](https://github.com/ashandarei/02-GoA): carpeta de los PAK, partidas y contenido de 0.2 en Steam.
- [KH-3D-SAVE-PNG](https://github.com/eggyc17/KH-3D-SAVE-PNG): nombre de la partida de Dream Drop Distance en Epic.
