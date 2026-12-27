[English](en/network-setup.md) · **Español**

# Poner en marcha la red oficial

Guía para la persona titular. Al terminar habrá un servidor en internet **que solo puede abrir su dueño**. Se abre cambiando la protección del paso 3 a **Standard Protection**: queda pública la dirección propia y las internas de Vercel siguen cerradas.

**Estado del 2026-12-27:** abierto en `gummihub.aruger.dev`, con la base de datos y los archivos en Neon.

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

**Hecho el 2026-12-27**, en un servidor en casa. Es opcional: sin él, los mods van con lo demás. Con él, allí solo están los ya revisados. Sirve cualquier almacén compatible con S3 que admita el nombre del _bucket_ en la ruta (`https://servidor/bucket/archivo`). En Vercel se añade:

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

1. Crea un contenedor o una máquina virtual con **Debian 13** solo para esto: 2 núcleos, 1 GB de memoria y el disco que quieras dedicar a los mods. Si es un contenedor, que sea sin privilegios. Lo ideal es que no llegue al resto de la red de casa: basta con que salga a internet.
2. Copia dentro [`deploy/mods-store.sh`](../deploy/mods-store.sh) y ejecútalo como `root`. Instala [Garage](https://garagehq.deuxfleurs.fr/documentation/quick-start/), que guarda los archivos, y `cloudflared`, y crea un _bucket_ privado con una clave que solo sirve para él. Garage no se ve desde la red de casa:

   ```bash
   bash mods-store.sh install
   ```

3. En Cloudflare, en **Networking → Tunnels**, crea un túnel y copia solo su _token_, el texto largo del comando que enseña. El programa lo pide sin mostrarlo:

   ```bash
   bash mods-store.sh tunnel
   ```

4. En ese túnel, añade una ruta **Published application** con una dirección nueva, por ejemplo `mods.ejemplo.dev`, y `http://127.0.0.1:3900` como servicio.
5. No pongas delante Cloudflare Access ni otra página de acceso: GummiHub no podría entrar. Lo que protege es que cada descarga necesita una dirección firmada, que caduca en 5 minutos. En **Caching → Cache Rules**, que esa dirección no se guarde en caché.
6. Este comando enseña los valores que van en Vercel. No los pegues en ningún otro sitio:

   ```bash
   bash mods-store.sh key
   ```

7. Guarda copias de ese disco. `gumminet backup` también se lleva los mods.

Probado el 2026-12-27 con el código del servidor y a través del túnel: un archivo de 150 MB se guarda en partes y vuelve igual, una descarga cortada se puede continuar y una dirección cambiada se rechaza. La descarga tardó 66 segundos, unos 18 Mbit/s, que se reparten entre todas las que haya a la vez. Falta medirlo desde otra red.

## Si se queda pequeño

El mismo servidor funciona como programa normal en un VPS con `gumminet serve`, con la misma base de datos y los mismos archivos o llevándolos con una copia.
