[English](en/code-mods.md) · **Español**

# Mods con código

Un PAK solo contiene datos que lee el juego. Un script de Lua o una DLL son programas. En KH3 los ejecuta [UE4SS](https://docs.ue4ss.com), un cargador que se inicia con el juego.

## Qué reconoce GummiHub

Al importar un ZIP o una carpeta, `crates/contents/src/package.rs` mira los nombres y separa lo que hay:

| Contenido                            | Resultado                                                                          | Destino en el juego               |
| ------------------------------------ | ---------------------------------------------------------------------------------- | --------------------------------- |
| Un `.pak`                            | Un mod. Varios PAK son varios mods                                                 | `Content\Paks\~GummiHub`          |
| `<nombre>\Scripts\main.lua`          | Un mod de Lua, con toda su carpeta                                                 | `Binaries\Win64\ue4ss\Mods`       |
| `<nombre>\dlls\*.dll`                | Un mod de C++, con toda su carpeta                                                 | `Binaries\Win64\ue4ss\Mods`       |
| `dwmapi.dll` y `ue4ss\UE4SS.dll`     | UE4SS, con los mods que trae de serie                                              | `Binaries\Win64`                  |
| `Kingdom Hearts 3\VTableLayout.ini`… | Los ajustes que UE4SS publica para este juego. Van por delante de los suyos        | `Binaries\Win64\ue4ss`            |
| `gummihub.json`                      | Todo lo de dentro es un solo mod, descrito por su autor ([formato](manifiesto.md)) | El que corresponda a cada archivo |

Los PAK de una misma descarga que cambian los mismos archivos son variantes: quedan desactivados para que elijas uno.

El resto (capturas, textos, instaladores) se ignora. Nada se ejecuta al importar. Los archivos se guardan en la biblioteca con la extensión `.pak`, también las DLL, para que no se puedan abrir por error.

## Importación segura

Se rechaza el archivo completo, sin extraer nada, si tiene:

- rutas absolutas, con `..`, con nombres reservados de Windows o con flujos alternativos;
- enlaces simbólicos o puntos de reanálisis;
- nombres repetidos, también si solo cambian las mayúsculas;
- más de 20 000 archivos o demasiados niveles de carpetas;
- contraseña o un método de compresión que no sea el habitual.

El espacio se comprueba antes con el tamaño declarado, y la lectura se corta si un archivo contiene más de lo que dice.

Solo se abre ZIP. Un RAR o 7z se extrae a mano y se usa «Añadir mods», «Desde una carpeta»: el resultado es el mismo mod.

## Consentimiento

Un mod con código puede hacer lo mismo que cualquier programa. GummiHub no puede saber si es seguro. Por eso:

- se importa desactivado;
- al activarlo se muestra de qué archivo salió, de qué página si se sabe, y qué scripts y DLL ejecuta;
- la aceptación vale para esa versión exacta y en ese equipo. Una actualización o un perfil compartido vuelven a preguntar;
- mientras falte la aceptación, no entra en el juego;
- al usar una biblioteca que ya existía en otra carpeta se vuelve a preguntar, porque pudo aceptarlo otra persona;
- si en `ue4ss` queda código que no es de tu perfil, se avisa antes de jugar: UE4SS lo iniciaría.

## UE4SS llega solo

Al aceptar un mod con código, GummiHub descarga UE4SS si no está en la biblioteca, le añade los ajustes de este juego y lo activa. Lo mismo al recibir un mod o cambiar a un perfil que ya estaban aceptados. La ventana de consentimiento lo dice antes.

- Es siempre la misma versión, la 4.0.0, desde su [página oficial](https://github.com/UE4SS-RE/RE-UE4SS/releases/tag/v4.0.0). Su tamaño y su SHA-256 están escritos en `apps/desktop/src-tauri/src/loader.rs`: otro archivo se rechaza. Cambiar de versión requiere una versión nueva de GummiHub.
- Aceptar el mod acepta también ese UE4SS exacto. Uno que traiga la persona, u otro mod, se sigue preguntando.
- Si ya hay un UE4SS aceptado pero apagado, activar un mod con código lo enciende. Si se apaga a mano, se queda apagado y el perfil avisa.
- Si la descarga falla, se reintenta en Descargas o con el botón del perfil. Al abrir GummiHub no se descarga nada.

### Por qué los ajustes son de GummiHub

Los que publica UE4SS 4.0.0 para KH3 no valen para el ejecutable de Steam (compilación 14790811): el juego no los encuentra o se cierra en el menú. GummiHub incluye los suyos en `apps/desktop/src-tauri/ue4ss-kh3`, con estos cambios:

- dos firmas nuevas: `FName_Constructor.lua` no encontraba nada y `StaticConstructObject.lua` encontraba otra función;
- apagados `HookLoadMap`, `HookInitGameState`, `HookBeginPlay`, `HookEndPlay`, `HookAActorTick` y `HookGameViewportClientTick`: UE4SS supone una posición que en este juego ocupa otra función. Un mod que use esos avisos no los recibirá;
- sin la ventana de depuración, que se abría a cualquiera.

Si la biblioteca ya tiene ajustes para KH3, se respetan. Si son los originales, el juego se cerrará: hay que quitarlos y pulsar «Descargar UE4SS».

## UE4SS es uno solo

- La biblioteca tiene un único UE4SS con varias versiones. Importar otro añade una versión.
- Si un mod trae el suyo, se guarda como otra versión y se sigue usando el que había. GummiHub avisa si una DLL venía con uno distinto.
- `mods.txt`, la lista de lo que UE4SS inicia, la escribe GummiHub a partir de la original: añade tus mods por prioridad y siempre antes de `Keybinds`. Primero van los que otros necesitan.
- Un mod puede sustituir a uno de los que trae UE4SS, como `Keybinds`.
- `enabled.txt` no se copia, porque inicia un mod aunque la lista diga lo contrario.
- Los nombres de carpeta se ajustan a letras sin acentos, números, `_` y `-`. Si tenían otras letras, se añade un código para que no coincidan. UE4SS no encuentra otros en su lista.
- No se aceptan las versiones 2 y 3. La 2 sustituye `xinput1_3.dll`, que en KH3 es un archivo original.

## Ajustes que editas tú

Los `.ini`, `.json`, `.txt` y similares de `ue4ss` están pensados para editarse. Si cambias uno, GummiHub lo deja como está y no lo borra al desactivar el mod. En Inicio se ve cuáles son y se pueden sustituir por los del perfil. Si no lo has tocado, sigue a la versión del mod. Los scripts y las DLL alterados sí son un conflicto y se pregunta.

## Amigos en el juego

GummiMulti muestra los amigos de GummiNet en el menú del juego. Al pulsar Jugar con ese mod activado, GummiHub los pide a la red y los deja en `.gummihub\friends.txt`, dentro de la carpeta del juego.

- Se escriben el usuario, el nombre visible y el número de la cuenta de Steam de cada amigo. La sesión no sale de GummiHub. La ventana de consentimiento lo dice antes.
- Al pedirlos, GummiHub dice a la red cuál es tu cuenta de Steam. Solo la reciben tus amigos, y es lo que permite invitaros sin que GummiNet intervenga: la invitación y la partida van por Steam.
- El juego se abre sin esperar a la red. El mod lee el archivo cada vez que muestra la lista.
- La primera línea es el estado: `friends`, `signedOut`, `off` o `unreachable`. Después, un amigo por línea: usuario, nombre y cuenta de Steam, separados por tabuladores. La cuenta falta si ese amigo no ha jugado con el mod en 90 días. Sin conexión se conserva la lista de la última vez.
- El archivo se borra al volver a aplicar el perfil sin el mod, al jugar sin mods, al cerrar sesión, al entrar con otra cuenta, al borrar la cuenta y al desactivar la red.
- Lo recibe el mod con el `id` `arugerdev.gummimulti`. Nadie comprueba que un `id` sea de quien dice ser, pero un mod con código aceptado ya puede leer lo mismo que la persona.

## Límites

- UE4SS con un script de Lua se ha probado en un solo equipo, con la compilación 14790811 de Steam: menú, partida nueva y primeras escenas. Los mods de C++ y el resto de la campaña no. `BPModLoaderMod`, que viene con UE4SS, da un error al iniciarse y no funciona.
- Si Square Enix actualiza el juego, las firmas pueden dejar de valer y hará falta otra versión de GummiHub.
- Un mod de C++ solo sirve para la versión de UE4SS para la que se compiló. GummiHub no puede comprobarlo.
- UE4SS inicia los mods de C++ antes que los de Lua, sea cual sea el orden.
- Los mods Blueprint (`ModActor`) se rechazan. Necesitan `BPModLoaderMod`, y nadie ha confirmado que funcione aquí.
- Dos mods pueden ser incompatibles sin compartir archivos. Eso no se detecta.
