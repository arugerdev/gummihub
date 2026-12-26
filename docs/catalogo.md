[English](en/catalogue.md) · **Español**

# Catálogos

Un catálogo es una lista de mods en un archivo `.json`. Lo puede publicar cualquiera en una dirección `https`, sin pedir permiso a GummiHub. El equipo de revisión de la red puede pegar el enlace en «Explorar», «Orígenes», para traer sus mods. Los demás no ven esa parte.

- Esquema: [gummihub-catalog-1.schema.json](schemas/gummihub-catalog-1.schema.json)
- Ejemplo: [ejemplo-catalogo.json](schemas/ejemplo-catalogo.json), con mods inventados

El catálogo no contiene los mods. Dice dónde están, cuánto ocupan y su SHA-256. **Incluye solo archivos que tengas permiso para distribuir.** De los demás pon únicamente la página, sin `versions`: GummiHub la abrirá y cada persona descargará el mod allí.

## Publicarlo

1. Copia el ejemplo y cámbialo. El esquema describe cada campo.
2. Calcula el SHA-256 y el tamaño de cada archivo. [GummiForge](gummiforge.md) los muestra al crear el paquete. También puedes usar PowerShell:

   ```powershell
   Get-FileHash mi-mod.zip; (Get-Item mi-mod.zip).Length
   ```

3. Súbelo a una dirección fija, por ejemplo a un repositorio de GitHub, y comparte el enlace al archivo tal cual (`raw.githubusercontent.com`).

## Reglas

- El `id` de un mod no cambia nunca. Con él se detectan las versiones nuevas.
- Las versiones van de la más reciente a la más antigua. Las que tienen `preview` no se ofrecen como actualización.
- No cambies un archivo ya publicado: publica otra versión. Quien tenga el catálogo anterior vería que no coincide y lo rechazaría.
- Un error en cualquier parte invalida el catálogo completo. Se conserva la última copia correcta.
- 4 MiB y 5000 mods como máximo.

El número de `schema` sube cuando un lector antiguo interpretaría mal el archivo. Los campos desconocidos se ignoran.

GummiHub no revisa los catálogos ni incluye ninguno. Añadir uno es confiar en quien lo publica para saber qué hay, no para ejecutar código: eso se sigue preguntando en cada mod.
