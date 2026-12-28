[English](en/mods.md) · **Español**

# Mods y perfiles

El código está en `crates/contents` (qué hay dentro), `crates/library` (archivos) y `crates/storage/src/catalog.rs` (datos).

## Biblioteca

Está fuera del juego, en los datos de la aplicación o en la carpeta que elijas en Ajustes:

| Elemento     | Uso                                                                             |
| ------------ | ------------------------------------------------------------------------------- |
| `library.db` | Mods, versiones, archivos que contiene cada una, perfiles y su orden            |
| `files`      | Los archivos de los mods. El nombre es su huella SHA-256, así que no se repiten |
| `incoming`   | Copia en curso. Se vacía al empezar la siguiente                                |

Importar copia los archivos, comprueba la copia y solo después los registra. El original no se toca y nada se ejecuta. De un ZIP se guarda lo que sirve, no el ZIP.

Si la biblioteca elegida no aparece, por ejemplo porque su disco está desconectado, GummiHub no crea otra vacía en su lugar: aplicarla quitaría todos los mods del juego. Tampoco si falta `library.db` pero quedan mods en `files`. Empezar una vacía es siempre una elección explícita.

No puede estar dentro del juego, porque este cargaría todos los mods.

## Qué se acepta

En los juegos de la colección 1.5+2.5 es distinto: está en [su página](kh15-25-steam.md), y los de 2.8, en [la suya](kh28-steam.md). En Kingdom Hearts III, PAK, ZIP y carpetas. Pueden contener PAK, scripts de Lua, DLL y UE4SS: está en [mods con código](codigo.md).

Un PAK tiene que ser de Unreal, con índice legible, íntegro y de versión 4 o anterior. Se rechazan los cifrados, los de versiones más nuevas y los de tipo Blueprint (contienen `ModActor`). Si no contiene nada en la carpeta de KH3, se acepta con un aviso.

La huella comprueba que el archivo no ha cambiado. No dice quién lo hizo ni si es seguro.

## Perfiles

- Cada perfil tiene sus propios mods y sus versiones. Lo que se añade a uno no aparece en los demás, y quitarlo de uno no afecta al resto. El archivo de un mod que está en varios se guarda una sola vez y se borra cuando ninguno lo usa.
- Cada entrada guarda mod, versión exacta, orden y si está activado.
- El de arriba tiene prioridad. Al instalar recibe el número más alto: `0002-nombre-7_P.pak` va por delante de `0001-otro-3_P.pak`. El último número identifica al mod.
- Elegir o editar un perfil no cambia el juego. Se aplica al jugar, con el [despliegue reversible](despliegue.md).
- Un perfil puede tener mods cuyo archivo falta, al importarlo o al restaurarlo. Conservan su sitio, impiden jugar con ese perfil y se completan solos cuando el archivo exacto entra en la biblioteca.
- Se comparten como [GummiPack](gummipack.md).

### Estados anteriores

GummiHub guarda los mods activados, su versión y su orden cada vez que se instala el perfil, y también antes de sustituirlo al importar, restaurar o seguir sin los archivos que faltan. Conserva los 10 últimos de cada perfil y no repite dos iguales.

Mientras un estado use una versión, esa versión no se puede borrar suelta. Quitar el mod entero del perfil sí es posible: si al restaurar ya no está su archivo, se pedirá. Las partidas no forman parte de estos estados: tienen [sus propias copias](partidas.md).

## Conflictos

GummiHub muestra los archivos que dos mods activados tienen en común. Eso está comprobado. No detecta mods incompatibles que cambian archivos distintos, ni qué originales sustituyen, porque el índice del juego está cifrado.

## Archivos cambiados por otros

Si otro programa altera un mod instalado, se pregunta antes de tocarlo. Dejarlo como está desactiva ese mod en el perfil; continuar guarda la versión ajena en `.gummihub\preserved` y no la vuelve a poner. Una alteración que conserva el mismo tamaño solo se detecta cuando hay otro cambio que aplicar.
