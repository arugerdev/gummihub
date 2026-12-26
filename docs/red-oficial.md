[English](en/official-network.md) · **Español**

# La red oficial

**Estado: aceptada el 2026-12-26. Fase 10 funcionando en internet, cerrada al público**, con unas [comprobaciones pendientes](despliegue-red.md#6-qué-se-ha-comprobado). La fase 11 está hecha en el código y [cómo funciona](gumminet.md#mods) está descrito, y también la 12 y la 13. Falta ponerlas en ese servidor. El resto, sin implementar. Datos consultados el 2026-12-26. Los precios y límites cambian: hay que volver a mirarlos antes de abrir cuentas.

## Qué cambia

| Ahora                                                     | Con la red oficial                                                  |
| --------------------------------------------------------- | ------------------------------------------------------------------- |
| Cada comunidad pone su servidor y se escribe la dirección | Una sola red, ya configurada. No se pide ninguna dirección          |
| El servidor solo guarda listas de mods                    | Guarda también los mods aprobados                                   |
| Los mods se buscan en GitHub o en catálogos ajenos        | Se buscan en la red y se instalan con un clic                       |
| Un código trae un perfil y cada mod viene de su sitio     | El código trae el perfil y descarga solo todo lo que esté en la red |
| Nadie decide sobre lo suyo                                | Administración puede aprobar lo suyo, y queda anotado               |

Se aprovechan las cuentas, los papeles, la revisión, las denuncias, los códigos, la nube, la cola de descargas y la instalación reversible.

## Dónde se aloja

| Pieza          | Propuesta   | Gratis al mes                                             | Al llegar al límite                                                           |
| -------------- | ----------- | --------------------------------------------------------- | ----------------------------------------------------------------------------- |
| Servidor y web | Vercel      | 100 GB de tráfico, 1 millón de peticiones, 4 h de cálculo | Puede pararse hasta 30 días                                                   |
| Base de datos  | Neon        | 1 GB, 100 horas de cálculo, 5 GB de tráfico               | Sin espacio no guarda; sin horas o tráfico, se detiene hasta el mes siguiente |
| Imágenes       | Neon        | 5 GB guardados. Las descargas salen de los mismos 5 GB    | Se detiene también la base de datos hasta el mes siguiente                    |
| Mods           | Por decidir | [Las opciones](#dónde-guardar-los-mods)                   | Depende de cuál                                                               |

- **Neon y no Supabase.** El plan gratuito de Supabase se detiene tras una semana sin uso, no incluye copias y limita cada archivo a 50 MB, con 1 GB en total y 5 GB de descargas. Un mod de 50 MB agotaría esas descargas con unas 100 personas.
- **Los archivos no pasan por Vercel**, que admite 4,5 MB por petición. El servidor da un permiso que caduca y GummiHub sube o descarga directamente. El almacén es privado.
- **Coste al crecer.** R2 cobra 0,0185 $ por GB y mes a partir de 10 GB: unos 1,70 $ al mes con 100 GB y unos 9 $ con 500 GB.
- **Sin sustos.** El servidor deja de aceptar archivos antes de llegar al límite de espacio. R2 puede pedir una tarjeta y la persona titular prefiere no darla, así que las imágenes y, de momento, los mods están en Neon ([decisión 056](decisiones.md)).
- **Vercel gratis es solo para uso personal y no comercial.** Con anuncios o ingresos habría que pagar. No está claro qué pasa con las donaciones.
- **Rust en Vercel está en beta.** El servidor ya funciona allí. La alternativa es otro alojamiento para el mismo programa.
- **Mudarse a un VPS.** El servidor sigue siendo un programa normal con PostgreSQL y un almacén compatible con S3, así que se puede llevar entero.

Gratis no garantiza «siempre activa». Si la red cae, los perfiles y mods ya descargados siguen funcionando.

### Dónde guardar los mods

El servidor admite un almacén aparte para ellos ([decisión 065](decisiones.md)).

| Opción                         | Gratis                        | A tener en cuenta                                                                                      |
| ------------------------------ | ----------------------------- | ------------------------------------------------------------------------------------------------------ |
| Servidor en casa, con un túnel | Lo que quepa en el disco      | Si se apaga, no hay descargas. Usa la subida de casa. Cloudflare puede limitar el reparto              |
| Tigris                         | 5 GB y descargas sin coste    | Sin tarjeta al empezar. No dice qué pasa al llegar al límite. Falta confirmar que admita esta conexión |
| Cloudflare R2                  | 10 GB y descargas sin coste   | Puede pedir tarjeta. Se cobra lo que pase                                                              |
| Neon, como ahora               | 5 GB al mes, con las imágenes | Solo para pruebas: unas 100 descargas de un mod de 50 MB                                               |

Se puede empezar con una y cambiar después.

## Cómo entra un mod

1. **Se sube** con nombre, descripción, capturas, versión, autoría, permiso y dependencias.
2. **Comprobación automática.** Rechaza programas, instaladores, repetidos y archivos que no se pueden leer. Señala el código.
3. **Cuarentena.** Nadie más puede verlo ni descargarlo.
4. **Revisión.** Quien modera lo descarga a una zona aparte, lo pasa por el antivirus de Windows, mira el informe y lo prueba en el juego.
5. **Se aprueba o se rechaza** con un motivo. Cada versión nueva pasa por lo mismo.
6. **Retirada urgente.** Deja de descargarse y GummiHub avisa a quien lo tiene.

GummiHub solo instala el archivo exacto que se aprobó.

| Tipo de mod                  | Quién puede enviarlo                            |
| ---------------------------- | ----------------------------------------------- |
| Contenido (`.pak`)           | Cualquier cuenta, con límites para las nuevas   |
| Con código (Lua, C++, UE4SS) | Solo personas autorizadas, con revisión a fondo |

CurseForge combina antivirus, rechazo de ejecutables, análisis y personas. Aun así, en 2023 se repartió malware desde cuentas de autores conocidos que el antivirus no detectó. De ahí salen dos reglas: revisar también las actualizaciones y exigir un segundo factor a moderación y administración.

Aprobar reduce el riesgo, no lo elimina. Se avisa a quien descarga, pero trasladarle la responsabilidad no libera a la red de atender denuncias y retirar lo dañino o copiado.

## Crear e importar

| Función                           | Cómo queda                                                            |
| --------------------------------- | --------------------------------------------------------------------- |
| Buscar en GitHub, URL y catálogos | Se quita para el público. Moderación los usa para traer mods a la red |
| Importar un archivo del equipo    | Se mantiene, con aviso de que nadie lo ha revisado                    |
| Crear mods                        | Oculto hasta activarlo en Ajustes. Para repartirlo hay que enviarlo   |

GummiHub es de código abierto: quien quiera puede modificar su copia y saltarse un botón oculto. Por eso lo que protege al resto está en el servidor, que solo reparte lo aprobado.

## Mods de Nexus

Que un mod sea seguro no basta para copiarlo. Nexus prohíbe volver a repartir archivos sin permiso de su autor y también copiar su web de forma automática. Citar al autor no sustituye el permiso.

1. **Invitar a autores** a publicar en la red. Es la mejor vía.
2. **Traer a mano** los que permiten redistribución, anotando el permiso y su autoría.
3. **Enlazar el resto**: ficha con el enlace a Nexus, descarga allí e importación del archivo.
4. **Registrar GummiHub en Nexus** para facilitar esa descarga. La descarga directa parece exigir cuenta Premium. Hay que confirmarlo con Nexus.

## Plan

| Fase | Resultado                                                                                               |
| ---- | ------------------------------------------------------------------------------------------------------- |
| 10   | Prueba de Rust en Vercel, servidor con PostgreSQL y almacén de archivos, probado sin abrirlo al público |
| 10B  | Identidad y repositorio público en GitHub                                                               |
| 11   | Fichas de mods, envío, cuarentena, panel de moderación y segundo factor                                 |
| 12   | Explorar la red, instalar con un clic, actualizar y perfiles completos por código                       |
| 13   | GummiHub sin direcciones ni orígenes ajenos, y web con fichas y descarga de la aplicación               |
| 14   | Beta pública y 1.0                                                                                      |

## Qué pone la persona titular

- Cuentas de Vercel y Neon, y la del almacén de mods. Las claves se guardan en esos servicios, nunca en el repositorio.
- El dominio: `gummihub.aruger.dev`. Al ser propio, la red se puede mudar sin cambiar GummiHub.
- Normas, texto de privacidad y contacto para denuncias, revisados por alguien que conozca la ley europea.
- Alguien más de confianza para moderar cuando crezca. Con una sola persona, las revisiones se paran si no está.

## Fuentes

- Alojamiento: [Vercel](https://vercel.com/docs/plans/hobby), [límites de Vercel](https://vercel.com/docs/functions/limitations), [Rust en Vercel](https://vercel.com/docs/functions/runtimes/rust), [Neon](https://neon.com/pricing), [Supabase](https://supabase.com/pricing), [R2](https://developers.cloudflare.com/r2/pricing/), [permisos temporales de R2](https://developers.cloudflare.com/r2/api/s3/presigned-urls/), [Tigris](https://www.tigrisdata.com/pricing/).
- CurseForge: [moderación](https://docs.curseforge.com/docs/capabilities/moderation/overview), [incidente de 2023](https://blog.curseforge.com/safeguarding-our-community-curseforge-fighting-malware-incident-report/).
- Nexus Mods: [condiciones](https://help.nexusmods.com/article/18-terms-of-service), [envío de archivos](https://help.nexusmods.com/article/28-file-submission-guidelines), [uso de la API](https://help.nexusmods.com/article/114-api-acceptable-use-policy).
