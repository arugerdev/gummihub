[English](en/gumminet.md) · **Español**

# GummiNet

La parte de comunidad: compartir perfiles y capturas, encontrar los de otras personas y participar. Es opcional. Sin elegir un servidor, GummiHub no se conecta a ninguno.

**No existe ningún servidor público.** Habrá uno solo, la [red oficial](red-oficial.md). El programa está preparado para ella y probado en un equipo. Ponerlo en internet se explica en [Poner en marcha la red](despliegue-red.md).

## Qué guarda el servidor

| Guarda                                                        | No guarda                                                  |
| ------------------------------------------------------------- | ---------------------------------------------------------- |
| Usuario, nombre visible y descripción                         | Correo ni otros datos de contacto                          |
| Contraseña transformada con Argon2id, que no se puede leer    | La contraseña ni la clave de recuperación                  |
| [GummiPacks](gummipack.md): nombres, huellas y procedencia    | Archivos de mods                                           |
| Imágenes WebP sin información oculta                          | Vídeos u otros formatos                                    |
| La [nube](gummicloud.md) de quien la activa                   | Partidas                                                   |
| Comentarios, valoraciones, seguimientos, denuncias y registro | Direcciones de internet. Para los límites, solo una huella |

El título que se publica sustituye al nombre del perfil, que puede ser privado.

## Papeles

| Papel          | Puede                                                                                           |
| -------------- | ----------------------------------------------------------------------------------------------- |
| Sin cuenta     | Ver lo publicado e importar                                                                     |
| Miembro        | Publicar, comentar, valorar, seguir, pedir amistad, bloquear y denunciar                        |
| Revisión       | Además: aprobar, rechazar, retirar, atender denuncias, suspender a miembros y proponer desafíos |
| Administración | Además: cambiar papeles, suspender a quien revisa y leer el registro                            |

El servidor comprueba el permiso en cada petición. La interfaz solo oculta lo que no se puede usar.

Revisar contenidos no tiene relación con el repositorio: quien revisa publicaciones no gana permisos sobre el código, y quien mantiene el código no revisa publicaciones por ello.

## De la publicación a la retirada

1. **Validación.** El GummiPack tiene que ser legible y tener mods. Las imágenes se comprueban y pierden los metadatos.
2. **Cuarentena.** Cada versión queda en revisión. Solo la ven su autor y el equipo de revisión.
3. **Decisión.** La toma otra persona: nadie decide sobre lo suyo. Rechazar exige un motivo, que el autor recibe.
4. **Publicación** con un código como `ABCD-2345`. Si había una versión anterior aprobada, se sigue viendo hasta este momento. Se puede publicar sin aparecer en las listas, solo para quien tenga el código.
5. **Retirada** de una versión o de todo, por su autor o por revisión. Deja de verse y de importarse, y se avisa a quien la usaba. Los perfiles ya importados no se tocan.

Aprobar significa que alguien ha mirado el contenido, no que los mods sean seguros. La interfaz lo dice.

Los comentarios se ven al momento y se moderan después. Una denuncia guarda lo que decía el contenido, aunque luego cambie. El registro de decisiones no se puede editar, y cada entrada se conserva un año.

Suspender una cuenta cierra sus sesiones y oculta lo suyo. Se puede deshacer.

## Cuentas

- Al crear la cuenta se muestra una sola vez una clave de recuperación. Sirve una vez y al usarla se da otra. Sin contraseña ni clave, la cuenta se pierde.
- La sesión se guarda en las credenciales de Windows y dura 90 días sin uso. Cambiar la contraseña cierra las demás.
- El perfil es privado hasta que su dueño lo hace público. Lo publicado lleva siempre su nombre.
- «Lo uso» es una estadística voluntaria. Los desafíos se demuestran con una captura. GummiHub no lee nada del juego para esto.

## Llevarse los datos y borrar la cuenta

En Mi cuenta, «Exportar mis datos» crea una carpeta con `account.json` y las imágenes. Incluye todo lo que hay sobre la persona, salvo la contraseña, la clave y las sesiones, que no se guardan de forma legible. No incluye las denuncias que otras personas hayan hecho sobre ella.

«Borrar la cuenta» pide la contraseña y borra en el momento la cuenta, sus publicaciones, comentarios, valoraciones, relaciones, denuncias, avisos y nube. No se puede deshacer. Quien perdió el acceso puede pedirlo a quien mantiene el servidor, que lo hace con `gumminet erase <usuario>`.

## Cuánto se conserva

El servidor lo aplica cada día:

| Qué                                                              | Cuánto                        |
| ---------------------------------------------------------------- | ----------------------------- |
| Cuenta, publicaciones aprobadas, participación y nube            | Hasta que la persona lo borra |
| Versiones rechazadas o retiradas y comentarios retirados         | 90 días                       |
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

Se cuentan en la base de datos, con una huella de la dirección o la cuenta que se borra en un día o dos. Así valen aunque haya varias copias del servidor a la vez. La excepción son las peticiones por minuto, que cada copia cuenta en memoria.

Las imágenes de todas las publicaciones ocupan como mucho 4 GB. Al llegar, el servidor no acepta más, para no salir de lo gratuito.

## Dónde están los datos

- **PostgreSQL**: todo menos los archivos.
- **Almacén de archivos**: imágenes y copias diarias. Puede ser una carpeta o un servicio compatible con S3. La red usa el de Neon. Es privado: el servidor comprueba el permiso y da una dirección que caduca en 5 minutos.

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

En GummiHub, abre Comunidad y escribe `http://127.0.0.1:8790`. Crea dos cuentas, porque nadie puede aprobar lo suyo.

GummiHub rechaza una dirección sin cifrar que no sea la del propio equipo. En un VPS, delante tiene que haber un proxy con HTTPS. Con la base de datos pasa igual: fuera del propio equipo se exige cifrado y un certificado válido.

## Papeles y mantenimiento

El primer papel solo se puede dar así:

```powershell
cargo run -p gumminet -- role <usuario> admin
```

`gumminet` sin nada más muestra todos los comandos y ajustes.

## Copias de seguridad

**Cada día** el servidor deja una copia de la base de datos en el almacén y borra las de más de 30 días. No incluye las imágenes, que ya están allí. Protege de un error, pero no de perder el almacén.

**En otro equipo**, para tener también las imágenes:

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
- Una nube que vuelve atrás no pisa lo que hay en los equipos: se muestra como conflicto.

## Protocolo

JSON sobre HTTP, con las estructuras de `crates/community`, que comparten el servidor y la aplicación.

| Petición               | Para qué                                                            |
| ---------------------- | ------------------------------------------------------------------- |
| `GET /v1`              | Saber que es una comunidad y cómo se llama                          |
| `POST /v1/account`     | Crear cuenta, entrar, recuperar, cambiar contraseña, borrar y salir |
| `POST /v1/call`        | Todo lo demás: buscar, participar y moderar                         |
| `POST /v1/publish`     | Enviar una versión a revisión. Responde con su código               |
| `GET /v1/packs/{code}` | El GummiPack aprobado                                               |
| `GET /v1/images/{id}`  | Una imagen, o la dirección temporal donde está                      |
| `POST /v1/cloud`       | Guardar en la nube, si parte de la última revisión                  |
| `GET /v1/cloud/{id}`   | Leer algo de la propia nube                                         |
| `GET /v1/keep`         | Limpieza y copia del día. Exige `CRON_SECRET`                       |

La sesión va en `Authorization: Bearer`. Un rechazo responde `{"refusal": "…"}` con un motivo fijo, que la aplicación traduce.
