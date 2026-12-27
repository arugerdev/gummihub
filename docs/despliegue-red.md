[English](en/network-setup.md) · **Español**

# Poner en marcha la red oficial

Guía para la persona titular. Al terminar habrá un servidor en internet **que solo puede abrir su dueño**. Abrirlo al público es la fase 14.

**Estado del 2026-12-26:** funcionando en `gummihub.aruger.dev`, cerrado al público, con la base de datos y los archivos en Neon.

## Antes de empezar

- Crea tú las cuentas y acepta tú sus condiciones. Activa la verificación en dos pasos en las dos.
- Las claves van **solo** en Vercel. No las pegues en un chat, un documento ni el repositorio.
- Los nombres de los botones pueden cambiar un poco.

## 1. Base de datos: Neon

Se crea desde Vercel, después del paso 3, y así la clave pasa de un servicio a otro sin que nadie la copie. Además queda separada de otras bases de datos que tengas en Neon.

```powershell
npx vercel integration add neon --name gumminet --billing-plan free_v3 --meta region=fra1 --meta auth=false -e production --no-env-pull
```

## 2. Archivos: también en Neon

El mismo comando deja puestas las claves del almacén de Neon, que no pide tarjeta. Solo falta crear dentro un _bucket_ **privado** llamado `gumminet`, en la página **Object storage** de Neon.

Cualquier otro almacén compatible con S3 sirve igual, cambiando las variables `AWS_…` y `GUMMINET_BUCKET`.

## 3. Servidor: Vercel

1. Crea una cuenta en [vercel.com](https://vercel.com) con el plan **Hobby**. Es solo para uso no comercial.
2. Crea un proyecto llamado `gumminet`. En sus ajustes, pon `apps/vercel` como **Root Directory**.
3. En **Deployment Protection**, activa **Vercel Authentication** para **todos** los despliegues. Es lo que lo mantiene cerrado. Hazlo antes de subir nada.
4. En **Environment Variables**, añade como secretas:

| Nombre                   | Valor                    |
| ------------------------ | ------------------------ |
| `GUMMINET_BUCKET`        | `gumminet`               |
| `GUMMINET_CLIENT_HEADER` | `x-vercel-forwarded-for` |

Cuando el instalador esté publicado en GitHub, añade `GUMMINET_APP_VERSION` con su versión, por ejemplo `0.1.0`, y la [web](gumminet.md#la-web) mostrará el botón de descarga.

La página de privacidad dice que responde `arugerdev`. Si la ley pide otro nombre, ponlo en `GUMMINET_RESPONSIBLE` antes de abrirla. Lo verá todo el mundo.

La contraseña de la tarea diaria se inventa y se guarda sola con este comando, sin enseñarla:

```powershell
[guid]::NewGuid().ToString('N') + [guid]::NewGuid().ToString('N') | npx vercel env add CRON_SECRET production --sensitive
```

## 4. Subirlo

No hace falta publicar el código en GitHub. Se sube desde este equipo, en la carpeta del proyecto. Primero se inicia sesión, y se abre el navegador:

```powershell
npx vercel login
```

Después se elige el proyecto `gumminet`:

```powershell
npx vercel link
```

Y se sube:

```powershell
npx vercel deploy --prod
```

## 5. Dominio

La red usa `gummihub.aruger.dev`. En Vercel se añade en **Domains** y muestra un registro DNS, que se crea en Cloudflare, dentro de `aruger.dev`, con el proxy desactivado (**DNS only**). No hay que tocar ningún otro registro.

## 6. Qué se ha comprobado

| Comprobación                                                                      | Resultado                               |
| --------------------------------------------------------------------------------- | --------------------------------------- |
| Sin tu sesión de Vercel, el dominio no deja entrar                                | Correcto                                |
| Dónde se ejecuta y cuánto tarda en responder                                      | Frankfurt, unos 75 ms desde España      |
| Las pruebas del servidor contra la base de datos real                             | Correctas, en tablas aparte             |
| El almacén real guarda, entrega con dirección temporal y rechaza a quien no tiene | Correcto                                |
| Una copia de seguridad guardada desde este equipo                                 | Correcta                                |
| La tarea diaria en Vercel, con la protección puesta                               | Correcta, lanzada a mano. Deja su copia |
| La primera petición tras unos 7 minutos sin uso                                   | 0,9 segundos                            |
| Publicar una captura desde GummiHub en el servidor de internet                    | Pendiente: con la protección no entra   |

El primer papel de administración se da desde este equipo, con las claves de Vercel, que no se guardan en el disco:

```powershell
npx vercel env run -e production -- cargo run -p gumminet -- role <usuario> admin
```

Esa cuenta no puede moderar hasta activar la [verificación en dos pasos](gumminet.md#verificación-en-dos-pasos) en Mi cuenta. Lo mismo vale para las que ya tuvieran papel antes de la fase 11.

## 7. Almacén de los mods

**Sin hacer.** Es opcional: sin él, los mods van con lo demás. Con él, allí solo están los ya revisados. Sirve cualquier almacén compatible con S3 que admita el nombre del _bucket_ en la ruta (`https://servidor/bucket/archivo`). En Vercel se añade:

| Nombre                   | Valor                                      |
| ------------------------ | ------------------------------------------ |
| `GUMMINET_MODS_ENDPOINT` | Dirección, con `https`                     |
| `GUMMINET_MODS_REGION`   | La que indique el almacén                  |
| `GUMMINET_MODS_BUCKET`   | Nombre del _bucket_, privado               |
| `GUMMINET_MODS_KEY_ID`   | Identificador de la clave                  |
| `GUMMINET_MODS_SECRET`   | Clave, como secreta                        |
| `GUMMINET_MODS_ROOM_GIB` | Cuánto pueden ocupar los mods. Obligatoria |

Si ya hay mods aprobados, antes hay que copiar allí la carpeta `mods`, con los mismos nombres.

**En un servidor en casa:**

1. Crea un contenedor o una máquina virtual solo para esto, separado del resto de la red de casa.
2. Instala [Garage](https://garagehq.deuxfleurs.fr/documentation/quick-start/) y crea en él un _bucket_ privado y una clave que solo sirva para ese _bucket_.
3. Instala `cloudflared` y crea un [túnel](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/) con una dirección nueva, por ejemplo `mods.ejemplo.dev`, que lleve **solo** al puerto S3 de Garage. No publiques su puerto de administración ni el panel del servidor.
4. No pongas delante Cloudflare Access ni otra página de acceso: GummiHub no podría entrar. Lo que protege es que cada descarga necesita una dirección firmada, que caduca en 5 minutos.
5. En Cloudflare, desactiva la caché para esa dirección.
6. Guarda copias de ese disco. `gumminet backup` también se lleva los mods.

Antes de abrirlo hay que probar un mod de más de 100 MB y medir cuánto tarda desde fuera de casa.

## Si se queda pequeño

El mismo servidor funciona como programa normal en un VPS con `gumminet serve`, con la misma base de datos y los mismos archivos o llevándolos con una copia.
