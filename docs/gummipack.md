[English](en/gummipack.md) · **Español**

# GummiPack

Un GummiPack es un perfil guardado en un archivo `.gummipack` para compartirlo. Dice qué archivos exactos usa y en qué orden. **No contiene los mods**: quien lo recibe los consigue donde se publicaron. GummiHub puede descargarlos si el archivo dice de dónde y ese origen lo permite.

- Esquema: [gummipack-1.schema.json](schemas/gummipack-1.schema.json)
- Ejemplo: [ejemplo.gummipack](schemas/ejemplo.gummipack), con mods inventados

## Formato

Es JSON en UTF-8, de 1 MiB como máximo.

| Campo             | Contenido                                                                                             |
| ----------------- | ----------------------------------------------------------------------------------------------------- |
| `schema`          | Versión del formato. Ahora es `1`.                                                                    |
| `id`              | 32 cifras hexadecimales al azar. No cambia al exportar otra vez, y así se puede actualizar el perfil. |
| `name`            | Nombre del perfil, de 1 a 60 caracteres.                                                              |
| `game.id`         | `kh3`.                                                                                                |
| `game.steamBuild` | Opcional. Compilación de Steam desde la que se exportó. Solo sirve para avisar si es distinta.        |
| `mods`            | Mods activados, de mayor a menor prioridad.                                                           |
| `mods[].name`     | Nombre del mod.                                                                                       |
| `mods[].file`     | Nombre del archivo, sin carpeta. Ayuda a encontrarlo, pero no se usa para comprobarlo.                |
| `mods[].size`     | Tamaño en bytes. Solo informa.                                                                        |
| `mods[].sha256`   | Huella SHA-256 del archivo. Es lo que decide si es el mismo.                                          |
| `mods[].source`   | Opcional. De dónde salió: `provider`, `project`, `release`, `file` y `page`. Lo describe el esquema.  |

El origen solo se comparte si es público: nunca una dirección con parámetros, que podría llevar una clave. Al leerlo, uno desconocido o que no sea válido se ignora, y el mod se trata como si no lo tuviera. Si el perfil viene de un código, el servidor señala los mods que tiene la red, comparando las huellas. GummiHub siempre calcula la página de GitHub, Nexus Mods y GameBanana a partir del proyecto, así que nadie puede poner otra en su nombre.

No incluye rutas, datos de la persona, partidas ni mods desactivados. Los nombres del perfil, de los mods y de los archivos sí se comparten tal como están.

La huella demuestra que un archivo es el mismo, no quién lo hizo ni que sea seguro. El propio `.gummipack` no va firmado: cualquiera puede editarlo.

## Al importar

1. Se rechaza lo que no cumple el formato, es de otro juego o usa un esquema más nuevo.
2. Se leen completos los archivos que ya están en la biblioteca. Uno alterado cuenta como ausente y se aparta con el nombre `.damaged` hasta que haya una copia buena.
3. Se muestra qué falta y, si el perfil ya existe, qué cambiaría. No se modifica ningún perfil hasta confirmarlo.
4. El perfil se puede crear aunque falten archivos. Los que están en la [red](gumminet.md#mods) se descargan solos. Los demás se pueden [descargar](descargas.md), si se sabe de dónde, o elegir a mano. Solo se aceptan los exactos. Mientras falte alguno, no se puede jugar con él.

Si dos archivos del pack son versiones del mismo mod en la biblioteca de destino, se rechaza y se explica, porque un perfil solo puede usar una versión de cada mod.

## Cambios de formato

- El número de `schema` sube cuando un lector antiguo instalaría algo distinto de lo que dice el archivo. Un lector que no conoce el número no lo abre.
- Un campo nuevo que solo informa no sube el número. Los lectores ignoran los campos que no conocen.
- GummiHub seguirá leyendo los esquemas anteriores.

## Mods de varios archivos

Si el mod es un solo PAK, `sha256` es la huella de ese PAK, venga suelto o en un ZIP. En los demás casos es la huella de este texto en UTF-8, con `\n` al final de cada línea:

```text
gummihub-mod-1
id autora.espada-dorada 1.2.0
requires autora.base ^2.0
incompatible otro-autor.espada-roja *
<sha256> <tamaño> script/Menus/Scripts/main.lua
```

Las líneas `id`, `requires` e `incompatible` solo están si el mod trae [`gummihub.json`](manifiesto.md). Después va una línea por archivo, en el orden de `StoredPath`: por tipo (`pak`, `script`, `loader`, `loader-settings`) y ruta. Así el mismo mod es igual aunque se comprima otra vez.

Las dependencias viajan con el mod, no con el perfil. Los ajustes que edita cada persona no se comparten: son locales y podrían contener datos privados. Aceptar el código de un mod tampoco se comparte.
