[English](en/gumminet.md) · **Español**

# GummiNet

La parte de comunidad: compartir perfiles y capturas, encontrar los de otras personas y participar. Es opcional: se puede apagar en Ajustes, y entonces GummiHub no se conecta a ella.

**Abierta desde el 2026-12-27.** Hay una sola, la [red oficial](red-oficial.md), y GummiHub ya trae su dirección puesta. Lo descrito aquí está probado en un equipo. Ponerlo en internet se explica en [Poner en marcha la red](despliegue-red.md).

## Qué guarda el servidor

| Guarda                                                                       | No guarda                                                  |
| ---------------------------------------------------------------------------- | ---------------------------------------------------------- |
| Usuario, nombre visible y descripción                                        | Correo ni otros datos de contacto                          |
| Contraseña transformada con Argon2id, que no se puede leer                   | La contraseña ni la clave de recuperación                  |
| Clave de la [verificación en dos pasos](#verificación-en-dos-pasos), legible | Los códigos                                                |
| [GummiPacks](gummipack.md): nombres, huellas y procedencia                   | Archivos de mods que nadie haya enviado                    |
| Fichas y archivos de los [mods que alguien envía](#mods)                     | Qué mods tiene cada persona                                |
| Imágenes WebP sin información oculta                                         | Vídeos u otros formatos                                    |
| La [nube](gummicloud.md) de quien la activa                                  | Partidas                                                   |
| Comentarios, valoraciones, seguimientos, denuncias y registro                | Direcciones de internet. Para los límites, solo una huella |

El título que se publica sustituye al nombre del perfil, que puede ser privado.

## Papeles

| Papel          | Puede                                                                                                                |
| -------------- | -------------------------------------------------------------------------------------------------------------------- |
| Sin cuenta     | Ver lo publicado e importar                                                                                          |
| Miembro        | Publicar, comentar, valorar, seguir, pedir amistad, bloquear y denunciar                                             |
| Revisión       | Además: aprobar, rechazar, retirar, atender denuncias, suspender a miembros y proponer desafíos                      |
| Administración | Además: cambiar papeles, autorizar mods con código, aprobar algo propio, suspender a quien revisa y leer el registro |

Revisión y administración no pueden usar su papel hasta entrar con la [verificación en dos pasos](#verificación-en-dos-pasos).

El servidor comprueba el permiso en cada petición. La interfaz solo oculta lo que no se puede usar.

Revisar contenidos no tiene relación con el repositorio: quien revisa publicaciones no gana permisos sobre el código, y quien mantiene el código no revisa publicaciones por ello.

## De la publicación a la retirada

1. **Validación.** El GummiPack tiene que ser legible y tener mods. Las imágenes se comprueban y pierden los metadatos.
2. **Cuarentena.** Cada versión queda en revisión. Solo la ven su autor y el equipo de revisión.
3. **Decisión.** La toma otra persona. Solo administración puede decidir sobre algo suyo, y queda anotado aparte. Rechazar exige un motivo, que el autor recibe.
4. **Publicación** con un código como `ABCD-2345`. Si había una versión anterior aprobada, se sigue viendo hasta este momento. Se puede publicar sin aparecer en las listas, solo para quien tenga el código.
5. **Retirada** de una versión o de todo, por su autor o por revisión. Deja de verse y de importarse, y se avisa a quien la usaba. Los perfiles ya importados no se tocan.

Los mods tienen [pasos propios](#mods).

Aprobar significa que alguien ha mirado el contenido, no que los mods sean seguros. La interfaz lo dice.

Los comentarios se ven al momento y se moderan después. Una denuncia guarda lo que decía el contenido, aunque luego cambie. El registro de decisiones no se puede editar, y cada entrada se conserva un año.

Suspender una cuenta cierra sus sesiones y oculta lo suyo. Se puede deshacer.

## Mods

Se envían, se revisan y se instalan desde Explorar, también sin cuenta. [Qué pasa con cada descarga](descargas.md#los-mods-de-la-red).

**La ficha** dice nombre, versión, descripción, autoría, permiso, página, qué necesita y hasta 4 imágenes. El permiso es uno de estos:

| Permiso                     | Qué se publica                                               |
| --------------------------- | ------------------------------------------------------------ |
| El mod es de quien lo envía | Ficha y archivo                                              |
| Su autor permite repartirlo | Ficha y archivo. Hay que decir dónde lo permite              |
| No se sabe o no lo permite  | Solo la ficha, con un enlace a su página. No se sube archivo |

**El recorrido de un archivo:**

1. GummiHub mira dentro antes de enviarlo y enseña qué trae.
2. Lo sube directamente al almacén, a un sitio que solo admite ese tamaño y caduca en 15 minutos.
3. El servidor comprueba que es el que se anunció y mira dentro sin ejecutar nada.
4. Si lo admite, queda en cuarentena. Solo lo ven su autor y el equipo de revisión.

**No se admiten** programas, instaladores, otros archivos comprimidos dentro, lo que no se puede leer, lo que no se puede instalar, un archivo que ya está en otra ficha ni un contenido retirado por dañino. Se reconocen por cómo empiezan, no solo por el nombre.

**Código.** Quien no está autorizado no puede enviar mods con Lua, C++ o UE4SS. Autoriza administración, desde la página de cada persona. El informe lista los archivos con código y las líneas que conviene leer, como las que abren archivos o conexiones. Que no señale nada no demuestra que sea seguro.

**La revisión.** Para aprobar un archivo hay que confirmar tres cosas: que se ha analizado, que se ha probado en el juego y que se han comprobado autoría y permiso. GummiHub ayuda así:

- Lo descarga a una carpeta aparte y comprueba que es exactamente el que se va a aprobar.
- Lo analiza con el antivirus de Windows. Si no está disponible, lo dice y no lo da por bueno.
- Avisa si dentro ve algo distinto que el servidor.
- Lo añade a la biblioteca de quien revisa, solo si lo pide, para probarlo.
- Borra la descarga al decidir.

**Retirada urgente.** Además de retirar, avisa a quien lo tenga. El servidor publica la huella de lo dañino y cada GummiHub compara la lista con su biblioteca, así que nadie dice qué mods tiene. Se pide al abrir, como mucho una vez por hora, y solo si se está en una comunidad. GummiHub avisa y ofrece desinstalarlo: no quita nada solo. Administración y revisión pueden quitar el aviso si fue un error.

## Verificación en dos pasos

Pide, además de la contraseña, un código de una aplicación del móvil. Se activa en Mi cuenta. Es opcional para miembros y obligatoria para usar un papel.

- Cada código sirve una vez, y hay 10 intentos por hora.
- La clave de recuperación desactiva la verificación, salvo en cuentas con papel: si no, bastaría con robar esa clave.
- Si alguien con papel pierde el móvil, se quita desde la consola con `gumminet forget-code <usuario>`.
- El servidor tiene que poder leer la clave para comprobar los códigos. Está en la base de datos y en las copias, que hay que proteger.

## Cuentas

- Al crear la cuenta se muestra una sola vez una clave de recuperación. Sirve una vez y al usarla se da otra. Sin contraseña ni clave, la cuenta se pierde.
- La sesión se guarda en las credenciales de Windows y dura 90 días sin uso. Cambiar la contraseña cierra las demás.
- El perfil es privado hasta que su dueño lo hace público. Lo publicado lleva siempre su nombre.
- «Lo uso» es una estadística voluntaria. Los desafíos se demuestran con una captura. GummiHub no lee nada del juego para esto.

## Llevarse los datos y borrar la cuenta

En Mi cuenta, «Exportar mis datos» crea una carpeta con `account.json`, las imágenes y los archivos de tus mods. Incluye todo lo que hay sobre la persona, salvo la contraseña, la clave y las sesiones, que no se guardan de forma legible. No incluye las denuncias que otras personas hayan hecho sobre ella.

«Borrar la cuenta» pide la contraseña y borra en el momento la cuenta, sus publicaciones, comentarios, valoraciones, relaciones, denuncias, avisos y nube. No se puede deshacer. Quien perdió el acceso puede pedirlo a quien mantiene el servidor, que lo hace con `gumminet erase <usuario>`.

## Cuánto se conserva

El servidor lo aplica cada día:

| Qué                                                              | Cuánto                        |
| ---------------------------------------------------------------- | ----------------------------- |
| Cuenta, publicaciones aprobadas, participación y nube            | Hasta que la persona lo borra |
| Versiones rechazadas o retiradas y comentarios retirados         | 90 días                       |
| Archivos de mods rechazados o retirados                          | 7 días                        |
| Envíos de mods sin terminar                                      | 1 día                         |
| Lista de mods retirados por dañinos                              | Hasta que se quite el aviso   |
| Avisos y sesiones sin usar                                       | 90 días                       |
| Huella del nombre de una cuenta borrada, para que nadie lo ocupe | 90 días                       |
| Denuncias resueltas y registro de decisiones                     | 1 año                         |
| Copias de seguridad                                              | 30 días                       |

El registro puede nombrar a una cuenta borrada hasta que caduca.

## Límites

| Acción                      | Límite                                         |
| --------------------------- | ---------------------------------------------- |
| Peticiones                  | 600 por minuto y dirección                     |
| Crear cuentas               | 10 por hora y dirección                        |
| Entrar                      | 20 cada 10 minutos, por dirección y por cuenta |
| Publicar                    | 20 al día, con 5 en revisión a la vez          |
| Comentar                    | 30 por hora                                    |
| Denunciar                   | 20 al día                                      |
| Seguir, valorar y similares | 200 por hora                                   |
| Cambios en la nube          | 400 por hora                                   |
| Exportar los datos          | 10 por hora                                    |
| Imágenes                    | 4 por versión, de 700 KiB y 2560 píxeles       |
| Archivo de un mod           | 200 MB. Desempaquetado, 1 GB y 250 MB por PAK  |
| Hasta tener un mod aprobado | 50 MB y un mod en revisión                     |
| Comprobar archivos          | 60 al día                                      |

Se cuentan en la base de datos, con una huella de la dirección o la cuenta que se borra en un día o dos. Así valen aunque haya varias copias del servidor a la vez. La excepción son las peticiones por minuto, que cada copia cuenta en memoria.

Las imágenes y los mods ocupan como mucho 4 GB, y los mods, tres cuartas partes de ello. Al llegar, el servidor no acepta más, para no salir de lo gratuito. `GUMMINET_ROOM_GIB` cambia esa cifra. Con un almacén aparte, los mods revisados cuentan solo para el suyo.

## Dónde están los datos

- **PostgreSQL**: todo menos los archivos.
- **Almacén aparte para los mods**, opcional: solo los ya revisados. Se explica en [Poner en marcha la red](despliegue-red.md#7-almacén-de-los-mods).
- **Almacén de archivos**: imágenes, mods y copias diarias. Puede ser una carpeta o un servicio compatible con S3. La red usa el de Neon. Es privado: el servidor comprueba el permiso y da una dirección que caduca en 5 minutos.

Hay dos formas de ejecutarlo, con el mismo código: `gumminet serve`, un programa normal, y `apps/vercel`, para Vercel.

## Probar un servidor en tu equipo

Hace falta un PostgreSQL. Estas variables valen para todos los comandos:

```powershell
$env:DATABASE_URL = "postgres://usuario:clave@127.0.0.1:5432/base"
```

```powershell
$env:GUMMINET_FILES = "$env:TEMP\gumminet-archivos"
```

```powershell
cargo run -p gumminet -- serve
```

La web está en `http://127.0.0.1:8790`. Para que GummiHub use ese servidor en lugar de la red, inícialo así. Solo vale en una compilación de desarrollo:

```powershell
$env:GUMMIHUB_NETWORK = "http://127.0.0.1:8790"; pnpm dev
```

Crea dos cuentas, porque un miembro no puede aprobar nada.

GummiHub rechaza una dirección sin cifrar que no sea la del propio equipo. En un VPS, delante tiene que haber un proxy con HTTPS. Con la base de datos pasa igual: fuera del propio equipo se exige cifrado y un certificado válido.

## Papeles y mantenimiento

El primer papel solo se puede dar así:

```powershell
cargo run -p gumminet -- role <usuario> admin
```

La primera vez, esa cuenta tiene que activar la verificación en dos pasos en Mi cuenta.

`gumminet` sin nada más muestra todos los comandos y ajustes.

## Copias de seguridad

**Cada día** el servidor deja una copia de la base de datos en el almacén y borra las de más de 30 días. No incluye las imágenes ni los mods, que ya están allí. Protege de un error, pero no de perder el almacén.

**En otro equipo**, para tener también las imágenes y los mods:

```powershell
gumminet backup D:\copias
```

La copia se comprueba entera antes de darla por buena. Contiene todo lo del servidor, así que protégela igual.

```powershell
gumminet check D:\copias\gumminet-20261226-030000.copy
```

**Para volver a una**, de una carpeta o de las que enseña `gumminet copies`:

```powershell
gumminet restore gumminet-20261226-030000.copy
```

Al restaurar:

- No hace falta detener el servidor. Se cambia todo de una vez o nada.
- Lo que había se guarda 7 días más dentro de la base de datos. Durante ese tiempo ocupa sitio.
- Las cuentas borradas después de la copia **no vuelven**, salvo que se restaure en una base de datos nueva. Entonces hay que borrarlas a mano con `gumminet erase`.
- Todas las personas tienen que entrar otra vez.
- Los avisos de mods dañinos posteriores a la copia se conservan.
- Una nube que vuelve atrás no pisa lo que hay en los equipos: se muestra como conflicto.

## La web

El mismo servidor muestra una web en español e inglés: qué es GummiHub, cómo descargarlo y los mods publicados, con búsqueda y ficha. Enseña lo mismo que vería cualquiera sin cuenta.

- La dirección `/mods/ABCD-2345` abre la ficha en el idioma del navegador. Sirve para compartir.
- No reparte archivos: dice el código para instalarlo desde GummiHub.
- Un mod sin listar se abre con su código, y pide a los buscadores que no lo incluyan.
- No tiene _scripts_, _cookies_ ni nada de otros sitios, salvo las imágenes, que vienen del almacén.
- Cada página puede quedarse guardada un minuto delante del servidor. Es lo que puede tardar en desaparecer un mod retirado. La instalación lo comprueba siempre en el momento.

El botón de descarga aparece con `GUMMINET_APP_VERSION`, por ejemplo `0.1.0`, y lleva al instalador de esa versión en GitHub. Sin esa variable, la web dice que todavía no se puede descargar.

## Protocolo

JSON sobre HTTP, con las estructuras de `crates/community`, que comparten el servidor y la aplicación.

| Petición                   | Para qué                                                                                 |
| -------------------------- | ---------------------------------------------------------------------------------------- |
| `GET /v1`                  | Saber que es un servidor de GummiNet                                                     |
| `POST /v1/account`         | Crear cuenta, entrar, recuperar, cambiar contraseña, borrar y salir                      |
| `POST /v1/call`            | Todo lo demás: buscar, versiones, participar y moderar                                   |
| `POST /v1/publish`         | Enviar una versión a revisión. Responde con su código y, si lleva archivo, dónde subirlo |
| `GET /v1/packs/{code}`     | El GummiPack aprobado, con los mods que tiene la red                                     |
| `GET /v1/images/{id}`      | Una imagen, o la dirección temporal donde está                                           |
| `PUT /v1/files/{version}`  | Subir el archivo de un mod, si el servidor guarda en una carpeta                         |
| `POST /v1/files/{version}` | Comprobar lo subido y enviarlo a revisión                                                |
| `GET /v1/files/{version}`  | El archivo, o la dirección temporal donde está                                           |
| `POST /v1/cloud`           | Guardar en la nube, si parte de la última revisión                                       |
| `GET /v1/cloud/{id}`       | Leer algo de la propia nube                                                              |
| `GET /v1/keep`             | Limpieza y copia del día. Exige `CRON_SECRET`                                            |

La sesión va en `Authorization: Bearer`. Un rechazo responde `{"refusal": "…"}` con un motivo fijo, que la aplicación traduce.
