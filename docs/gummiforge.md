[English](en/gummiforge.md) · **Español**

# GummiForge

Herramienta para quien hace mods. Convierte una carpeta en un paquete que GummiHub puede importar, y antes dice qué fallaría y cómo resolverlo. Está en la aplicación, en «Crear mods», que se activa en Ajustes, y en la terminal, con `gummiforge`. Las dos usan el mismo motor (`crates/forge`) y crean el mismo archivo.

No prepara recursos de Unreal ni compila código: parte de lo que ya has hecho con tus herramientas. **No puede saber si un mod funciona dentro del juego.**

## Primer mod

```powershell
gummiforge new "Espada dorada" --id autora.espada-dorada
```

Copia en `pak` los archivos que cambias, con la misma ruta que en el juego. Después:

```powershell
gummiforge check "Espada dorada"
```

```powershell
gummiforge build "Espada dorada"
```

El resultado es `autora.espada-dorada-1.0.0.zip`, junto al proyecto. `install` lo añade además a tu biblioteca. Hasta que haya versiones publicadas, el programa se obtiene compilando el repositorio (`cargo build --release -p gummiforge`) y queda en `target\release`.

## Órdenes

| Orden                             | Qué hace                                                                              |
| --------------------------------- | ------------------------------------------------------------------------------------- |
| `new <carpeta>`                   | Crea un proyecto con la plantilla `content`, `lua` o `cpp`. La carpeta debe ser nueva |
| `describe <proyecto>`             | Muestra o cambia `gummihub.json`. También lo crea en una carpeta que ya tengas        |
| `check <proyecto>`                | Busca errores                                                                         |
| `conflicts <proyecto> <otros…>`   | Compara con otros proyectos, ZIP o PAK                                                |
| `try <proyecto> [--in <carpeta>]` | Simula la instalación                                                                 |
| `build <proyecto> [-o <archivo>]` | Crea el paquete. Solo sustituye otro con `--force`                                    |
| `install <proyecto>`              | Lo añade a tu biblioteca de GummiHub                                                  |

`gummiforge --help` tiene todas las opciones. Con `--lang en`, los mensajes salen en inglés. El programa termina con `0` si todo va bien, `1` si hay errores o no se puede completar y `2` si la orden está mal escrita.

`conflicts`, `try` e `install` aceptan también un ZIP o PAK ya hecho. Una carpeta es siempre un proyecto, salvo en los `otros` de `conflicts`, donde puede ser un mod extraído.

La aplicación busca conflictos con los mods activados en tu perfil. La terminal, con los que le indiques.

## El proyecto

| En la carpeta                                                 | En el paquete                                                 |
| ------------------------------------------------------------- | ------------------------------------------------------------- |
| `gummihub.json`                                               | Igual. Es la [descripción del mod](manifiesto.md)             |
| `pak/KINGDOM HEARTS III/Content/…`                            | Un PAK, `<id>_P.pak`, con esos archivos                       |
| `code/Scripts/main.lua` o `code/dlls/main.dll`, y lo que usen | Una carpeta de mod de UE4SS                                   |
| Archivos `.pak` sueltos                                       | Igual. Para quien ya crea el PAK con otra herramienta         |
| `LEEME`, `LICENCIA`, `CAMBIOS`, `CREDITOS`… en `.txt` o `.md` | Igual. También con sus nombres en inglés                      |
| Lo demás: fuentes, imágenes, archivos ocultos                 | No va. `check` dice qué se queda fuera, para que no sorprenda |

GummiForge solo escribe dentro del proyecto al crearlo y al guardar la descripción. El paquete no se puede guardar dentro.

## Qué comprueba

- **Errores**, que impiden crear el paquete: descripción incompleta, rutas que el juego no leería, recursos sin preparar o sin su `.uexp`, PAK dañados o demasiado nuevos, código que UE4SS no iniciaría, DLL de 32 bits, UE4SS incluido en el mod, enlaces y nombres que Windows no admite.
- **Avisos**, que no lo impiden: por ejemplo, un recurso que parece hecho con otra versión de Unreal.
- **Notas**: lo que se queda fuera o que el mod necesita UE4SS.

Cada uno muestra los archivos y la solución. No se ejecuta nada del mod: las DLL y los scripts solo se leen. Que no haya errores tampoco significa que el mod sea seguro.

## Simulación

`try` crea el paquete, lo importa en una biblioteca temporal y lo instala en una carpeta de pruebas con el mismo código que se usa para el juego. Luego lo quita y comprueba que no queda nada. Con `--in` lo vuelve a instalar en una carpeta vacía que elijas, para que puedas mirarlo. El juego no se abre ni se toca.

## Paquetes reproducibles

Los mismos archivos dan siempre el mismo ZIP, byte a byte, en cualquier equipo con la misma versión de GummiForge. No influyen las fechas, el orden ni la carpeta. Así otra persona puede repetir el paquete y comparar su SHA-256, que demuestra que el archivo es igual, no quién lo hizo.

Una versión futura podría comprimir de otra manera y cambiar el SHA-256. GummiHub reconoce el mod por su contenido y no por el ZIP, así que lo seguiría tratando como el mismo.

## Especificación del paquete

Cualquier programa puede crear uno. GummiForge no añade nada propio.

- ZIP sin contraseña, con archivos guardados tal cual o con Deflate. Valen las [mismas reglas](codigo.md#importación-segura) que para cualquier importación.
- `gummihub.json` en la raíz, según su [esquema](schemas/gummihub-1.schema.json).
- Los PAK, en cualquier carpeta. GummiForge los crea en la versión 4 del formato, sin comprimir, con punto de montaje `../../../`, porque es la que usa Unreal 4.17.
- El código, en `<nombre>/Scripts/main.lua` o `<nombre>/dlls/main.dll`. El nombre es el `id` con guiones bajos en lugar de puntos, porque UE4SS no admite puntos.
- Para que además sea reproducible: nombres ordenados, fecha 1980-01-01, permisos 0644 y nivel de compresión fijo.

## Sin comprobar

- Ningún paquete se ha cargado en el juego.
- Las reglas sobre recursos de Unreal salen de su formato público y de guías de la comunidad. No se han contrastado con archivos reales de KH3.
