[English](en/manifest.md) · **Español**

# gummihub.json

Archivo opcional con el que el autor de un mod lo describe. Va en la raíz del ZIP, o dentro de su única carpeta. Con él, todo lo que hay dentro es un solo mod.

- Esquema: [gummihub-1.schema.json](schemas/gummihub-1.schema.json)
- Ejemplo: [ejemplo-gummihub.json](schemas/ejemplo-gummihub.json), con mods inventados

[GummiForge](gummiforge.md) lo crea y lo comprueba, sin escribirlo a mano.

| Campo          | Contenido                                                                                                                                                                                                                            |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `schema`       | Versión del formato. Ahora es `1`.                                                                                                                                                                                                   |
| `id`           | Identificador que no cambia entre versiones, de 3 a 64 letras minúsculas, números, `.` y `-`. Empieza por letra o número y no acaba en punto. Antes del primer punto no puede ir un nombre reservado de Windows, como `con` o `aux`. |
| `name`         | Nombre visible, de hasta 60 caracteres.                                                                                                                                                                                              |
| `version`      | [Versión semántica](https://semver.org/lang/es/): `1.2.0`.                                                                                                                                                                           |
| `requires`     | Opcional. Mods que necesita, por identificador, con las versiones que sirven: `"^2.0"`, `">=1.4"`.                                                                                                                                   |
| `incompatible` | Opcional. Identificadores de mods con los que no funciona.                                                                                                                                                                           |

No hace falta declarar UE4SS: se exige a cualquier mod con código.

## Qué hace GummiHub

- Un ZIP con un `id` conocido es una versión nueva de ese mod.
- No deja jugar con un perfil si falta un mod necesario, su versión no sirve, hay dos incompatibles, se necesitan en círculo o dos ponen código distinto en el mismo sitio. Lo explica en el perfil.
- Inicia los scripts después de los que necesitan.
- No descarga los mods que faltan: dice cuáles son. Nadie comprueba que un `id` sea de quien dice ser.

El número de `schema` sube cuando un lector antiguo interpretaría mal el archivo. Los campos desconocidos se ignoran.
