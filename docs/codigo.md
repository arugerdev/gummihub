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

## Límites

- **UE4SS no se ha probado con GummiHub dentro del juego.** Tampoco hay confirmación pública de que la versión 4 funcione con la compilación actual de Steam. Hay avisos de cierres con la [3.0.1](https://github.com/UE4SS-RE/RE-UE4SS/issues/700) y de [firmas que no se encuentran](https://github.com/UE4SS-RE/RE-UE4SS/issues/1380).
- Un mod de C++ solo sirve para la versión de UE4SS para la que se compiló. GummiHub no puede comprobarlo.
- UE4SS inicia los mods de C++ antes que los de Lua, sea cual sea el orden.
- Los mods Blueprint (`ModActor`) se rechazan. Necesitan `BPModLoaderMod`, y nadie ha confirmado que funcione aquí.
- Dos mods pueden ser incompatibles sin compartir archivos. Eso no se detecta.
