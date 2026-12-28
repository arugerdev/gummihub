[English](en/decisions.md) · **Español**

# Decisiones

Registro breve. Una decisión se sustituye con otra entrada, no se borra.

## 001 · Base técnica (2026-12-25)

- **Tauri 2.13, no 3.** La 3 sigue en alfa.
- **TypeScript 6.0, no 7.** `typescript-eslint` 8 declara compatibilidad hasta la 6.0. Se revisará cuando admita la 7.
- **Rust estable con MSVC**, seleccionado en `rust-toolchain.toml`. Hay que instalarlo antes: rustup no descarga por su cuenta un canal que incluye la plataforma. Es el entorno de compilación que Tauri recomienda en Windows y evita depender del predeterminado de cada equipo.
- **pnpm** como único gestor de paquetes del frontend.
- **CSS propio y tipografías de Windows.** Dos vistas no justifican una biblioteca de componentes, y no se distribuyen fuentes de terceros.

## 002 · Tres crates (2026-12-25)

`gummi-core` no depende de nada. `games` aísla el registro de Windows y los formatos de Steam. `storage` aísla SQLite. No hay un trait de adaptador: con un solo juego no se sabe qué debe variar. Se extraerá con el segundo.

## 003 · La interfaz no envía rutas (2026-12-25)

El selector de carpetas se abre desde Rust y la ruta elegida no pasa por JavaScript. Así la interfaz no puede pedir que se lea una ubicación arbitraria y no hay conversiones de ida y vuelta. SQLite guarda las rutas como UTF-16 sin convertir, así que admite nombres de Windows que no son Unicode válido. El selector actual (`rfd` 0.18) no: trata esas carpetas como una cancelación. Es un caso muy raro y se revisará al actualizarlo. Cada comando propio exige un permiso explícito y no se concede ningún otro.

## 004 · Una carpeta elegida manda siempre (2026-12-25)

Si la carpeta elegida deja de ser válida, GummiHub lo explica y ofrece volver a la detección automática. No cambia de ubicación por su cuenta: en fases posteriores eso podría desplegar mods en otra instalación.

## 005 · Ajustes ilegibles (2026-12-25)

Si el archivo está dañado o es de una versión posterior, la aplicación abre con valores iniciales, avisa y ofrece crear otro. El original se renombra, nunca se borra. Un archivo bloqueado o un disco lleno no ofrecen esa salida, porque son problemas temporales.

## 006 · «Versión sin verificar» (2026-12-25)

La lista de compilaciones verificadas está vacía. Una instalación completa se muestra como «sin verificar» hasta que alguien pruebe esa compilación dentro del juego.

Abrir el juego no basta para verificarla: hará falta comprobar que admite mods y vuelve a su estado original (fases 3 y 4).

## 007 · El diario vive en la instalación (2026-12-25)

Diario, copias y bloqueo están en `.gummihub`, dentro del juego, y no en los datos de la aplicación. Así todo está en el mismo disco y se mueve sin copiar, sigue a la carpeta si cambia de sitio y no se pierde al restablecer los ajustes. Detalles en [despliegue](despliegue.md).

## 008 · La recuperación siempre deshace (2026-12-25)

Completar lo que faltaba exigiría confiar en archivos que pudieron cambiar desde entonces. Volver atrás solo necesita lo que ya está guardado.

## 009 · Lanzar bloquea la instalación (2026-12-25)

Steam no informa de lo que hace entre aceptar la orden y abrir el juego. En la primera ejecución real pasaron 2 min 6 s, sin ninguna señal en el registro de Windows. Durante ese tiempo GummiHub mantiene el bloqueo, hasta 15 minutos, para que nadie cambie archivos con el juego a punto de abrirse. Se pierde si se cierra GummiHub.

## 010 · Un solo botón «Jugar» (2026-12-25)

«Jugar sin mods» aparecerá cuando GummiHub pueda instalar mods; hoy haría lo mismo que «Jugar». Los archivos que no vienen con el juego se muestran como «no reconocidos», sin afirmar que sean mods.

## 011 · Carpeta propia para los mods (2026-12-25)

Se instalan en `Content\Paks\~GummiHub`, no en `~mods`. Así no se mezclan con los que alguien puso a mano, y todo lo de GummiHub se reconoce y se quita sin dudas.

## 012 · Lector de PAK propio (2026-12-25)

Solo lee el índice, con límites de tamaño, para rechazar lo que el juego no abriría y encontrar archivos repetidos entre mods. Son unas 200 líneas. La biblioteca `unpak` abarca extracción, compresión y cifrado, que aquí no hacen falta. No se extrae ni se ejecuta nada.

## 013 · Los perfiles apuntan a versiones exactas (2026-12-25)

Actualizar un mod solo afecta al perfil en uso. Una versión no se puede borrar mientras algún perfil la use. Volver a la anterior es elegirla.

## 014 · El juego cambia al jugar (2026-12-25)

Activar mods o cambiar de perfil solo modifica preferencias. Inicio muestra lo que va a cambiar, y se aplica con «Jugar». Sustituye a la 010: «Jugar sin mods» retira los de GummiHub sin alterar el perfil. Si hay archivos ajenos, avisa de que seguirán funcionando.

## 015 · Mods en una versión sin verificar (2026-12-25)

Las rutas se han comprobado en la instalación real, pero no hay mods probados en el juego. Se permite instalarlos con un aviso, una vez por compilación. Impedirlo dejaría GummiHub sin función.

## 016 · Compartir referencias, no archivos (2026-12-25)

Un [GummiPack](gummipack.md) lleva nombres, tamaños y huellas. No se ofrece incluir los PAK: GummiHub no puede saber si su autor permite distribuirlos. Desde la fase 7 también indica de dónde se descarga cada mod, si se sabe.

## 017 · Solo los mods activados (2026-12-25)

Los desactivados no afectan al juego y revelarían qué más tiene la persona. Al actualizar o restaurar un perfil, los que no aparecen en la lista se conservan desactivados.

## 018 · Un perfil puede estar incompleto (2026-12-25)

Exigir todos los archivos al importar obligaría a reunirlos antes de poder guardar nada. El perfil se crea, dice qué falta y no se puede jugar con él hasta completarlo o seguir sin esos mods de forma explícita.

## 019 · Estados anteriores automáticos (2026-12-25)

Se guardan al instalar y antes de sustituir, sin que haya que acordarse. Son el mismo tipo de lista que un GummiPack, así que comparar, importar y restaurar comparten las reglas. El límite de 10 evita retener versiones antiguas sin fin.

## 020 · Un ZIP se separa en mods (2026-12-25)

La identidad de un mod es su contenido, no el ZIP. Así un PAK suelto y el mismo dentro de un ZIP son uno solo, los perfiles compartidos siguen valiendo y el esquema del GummiPack no cambia. El ZIP no se conserva: ocuparía el doble. Consecuencia: no se puede recuperar el archivo original desde GummiHub.

## 021 · Un solo UE4SS (2026-12-25)

Es un mod más de la biblioteca, con versiones, y no puede haber dos. El que trae otro mod se guarda, pero no sustituye al que se usa. GummiHub no lo incluye. Cómo llega: [078](#078--ue4ss-llega-solo-2026-12-27).

## 022 · Aceptar código, versión a versión (2026-12-25)

Se pregunta al activar y no al importar, porque importar no ejecuta nada. La comprobación está en la biblioteca, así que ninguna pantalla puede saltársela.

## 023 · Los ajustes editados se respetan sin preguntar (2026-12-25)

Editar un `.ini` de UE4SS es lo normal. Tratarlo como conflicto preguntaría cada vez y pondría en riesgo los cambios. Consecuencia: después de editarlo, ese archivo no recibe los cambios de una versión nueva del mod.

## 024 · Manifiesto propio y opcional (2026-12-25)

No hay un formato común en los mods de KH3 que declare dependencias. [`gummihub.json`](manifiesto.md) es opcional y lo genera [GummiForge](gummiforge.md). Sin él solo se comprueba lo que se ve en los archivos.

## 025 · Copias de partidas antes de jugar con mods (2026-12-25)

Son automáticas porque el daño se descubre tarde. Restaurar es siempre manual, muestra las fechas y guarda antes lo que hay. No se separan por perfil hasta comprobar Steam Cloud.

## 026 · Un proyecto es una carpeta con sitios fijos (2026-12-25)

GummiForge no guarda ajustes propios ni pide elegir archivos uno a uno. Lo que está en `pak` y `code` se publica y lo demás no, y se dice. Así una fuente o un archivo privado no acaba en el paquete por descuido.

## 027 · GummiForge crea el PAK (2026-12-25)

La persona solo coloca archivos y no necesita UnrealPak. La versión 4 sin comprimir es la más sencilla que lee Unreal 4.17. El resultado se comparó byte a byte con el de [repak](https://github.com/trumank/repak), que no se incluye porque solo se distribuye desde Git.

## 028 · Reproducible con la misma versión (2026-12-25)

El ZIP es idéntico para la misma versión de GummiForge. Prometerlo para siempre obligaría a no actualizar nunca el compresor o a no comprimir. La identidad del mod no depende del ZIP, así que nada se rompe si cambia.

## 029 · La terminal no crea la biblioteca (2026-12-25)

`install` usa la biblioteca de la aplicación y falla si no la encuentra. Crear otra vacía en su lugar, por ejemplo con un disco desconectado, retiraría los mods del juego en la siguiente partida.

## 030 · Nexus Mods y GameBanana, solo su página (2026-12-25)

Sus condiciones piden registrar la aplicación o un acuerdo, y eso le corresponde a la persona titular. Mientras tanto se abre la página y se importa a mano, sin extraer datos de sus webs. Los detalles y las fuentes están en [descargas](descargas.md). La consecuencia es que GummiHub no puede avisar de versiones nuevas de esos mods.

## 031 · GitHub y catálogos abiertos (2026-12-25)

GitHub permite descargar sin cuenta y es donde se publica UE4SS. El [catálogo](catalogo.md) es un archivo que cualquiera aloja, así que no hace falta un servidor. GummiHub no trae ninguno puesto: elegirlo sería recomendar mods que nadie ha comprobado.

## 032 · Sin conexiones automáticas (2026-12-25)

GummiHub solo se conecta cuando se le pide. A cambio, las versiones nuevas no se ven hasta pulsar «Buscar novedades». Desde el 2026-12-26 se puede activar en Ajustes que las busque al abrirse. Viene desactivado y nunca descarga.

## 033 · Un archivo es el mismo o no sirve (2026-12-25)

Si el tamaño o el SHA-256 no coinciden, se borra y no hay opción de seguir. Al reanudar se compara además el identificador que da el servidor, porque el de archivos de GitHub no comprueba por su cuenta si el archivo ha cambiado.

## 034 · `ureq` con la seguridad de Windows (2026-12-25)

Es un cliente pequeño y sin servidor de tareas propio. Usa los certificados y el proxy de Windows, que es lo que espera un equipo de trabajo o con antivirus. La versión está fijada porque la parte que impide conectarse a la red local todavía no es estable en `ureq`.

## 035 · Lo descargado se añade solo, con condiciones (2026-12-25)

Pedir una descarga ya es pedir el mod. Se añade una vez, solo si el perfil en uso es el mismo que al pedirla, y antes se guarda su estado. Si se rechaza, no se insiste.

## 036 · Interfaz con barra lateral (2026-12-26)

La persona titular pidió rehacerla y dio imágenes de referencia: fondo casi negro, acento cian y un botón «Jugar» dominante. Se tomaron el estilo y la distribución. Lo que mostraban sin función real (otros juegos, comunidad, cuenta y horas de juego) no aparece. La referencia manda en el aspecto, no en el alcance.

Los mods viven dentro de su perfil, porque activarlos y ordenarlos depende de él.

## 037 · Las ilustraciones del juego no se incluyen (2026-12-26)

El fondo, el logotipo y el icono de Kingdom Hearts III se leen de la caché de Steam del equipo y no se copian. Así no se distribuye material ajeno. Si no están, se usa un fondo liso. Las portadas: [088](#088--logotipos-y-portadas-oficiales-leídos-del-equipo-2026-12-29). La persona puede elegir imágenes suyas.

## 038 · Barra de título propia (2026-12-26)

El buscador y los avisos comparten línea con los botones de la ventana. La consecuencia es que mover, maximizar y cerrar dependen de GummiHub y hay que probarlos en cada cambio.

## 039 · Iconos de Lucide (2026-12-26)

`lucide-react` tiene licencia ISC y solo se incluyen los iconos usados. Un botón que solo lleva icono tiene nombre para lectores de pantalla.

## 040 · GummiNet con Axum y SQLite (2026-12-26)

> La parte de SQLite la sustituye la 051.

El encargo proponía Axum y PostgreSQL «cuando corresponda». Se mantiene Axum y se cambia PostgreSQL por SQLite: el servidor queda en un programa y un archivo, con el mismo motor que ya usa GummiHub, y se puede probar en cualquier equipo. El límite es un solo servidor. Si una comunidad lo supera, habrá que migrar.

## 041 · Cuentas sin correo (2026-12-26)

Usuario, contraseña y una clave de recuperación que se muestra una vez. No guardar correos evita el dato más delicado y depender de un servicio de envío. A cambio, quien pierda las dos cosas pierde la cuenta.

## 042 · El servidor no guarda mods (2026-12-26)

Solo GummiPacks, texto e imágenes, por lo mismo que en la decisión 016. Un mod sin origen conocido no lo podrá descargar quien importe el perfil, y se avisa antes de publicar.

## 043 · Todo se revisa antes de verse (2026-12-26)

Cada versión, también las siguientes. Nadie decide sobre lo suyo, así que una comunidad necesita al menos dos personas. Los comentarios se moderan después, porque revisarlos antes impediría conversar.

## 044 · Un perfil publicado es de quien lo publicó primero (2026-12-26)

Se reconoce por su identificador. Así nadie publica una «versión nueva» del perfil de otra persona. Para compartir una variante se duplica el perfil, que recibe otro.

## 045 · Ningún servidor puesto (2026-12-26)

No existe uno oficial, así que la persona escribe la dirección. La sesión se guarda con `keyring` en las credenciales de Windows y la interfaz nunca la recibe.

## 046 · Los conflictos los decide la persona (2026-12-26)

Se comparan revisiones y no fechas, porque el reloj de un equipo puede ir mal. No se mezclan las dos listas: el orden de los mods importa y una mezcla podría no funcionar. Se ofrece conservar las dos.

## 047 · La nube no va cifrada frente al servidor (2026-12-26)

Una lista de mods es poco delicada y cifrarla exigiría otra clave que, al perderse, la haría irrecuperable. Se dice con claridad y no se envían rutas, partidas ni archivos.

## 048 · El nombre del perfil es de cada equipo (2026-12-26)

Todas las instalaciones empiezan con un perfil «Principal». Si el nombre se sincronizara, traer el de otro equipo chocaría siempre o renombraría el de los dos.

## 049 · Borrar la cuenta es inmediato y sobrevive a una restauración (2026-12-26)

El servidor conserva 90 días una huella de los nombres borrados y las copias duran 30, así que restaurar una no devuelve a quien se fue. La huella no es anónima: quien tenga los datos puede comprobar un nombre concreto.

## 050 · Copias con SQLite, sin otro programa (2026-12-26)

> Sustituida por la 053.

`VACUUM INTO` da una copia coherente con el servidor en marcha, sin dependencias nuevas. Programarla es tarea de quien mantiene el servidor.

## 051 · PostgreSQL en el servidor (2026-12-26)

Vercel no conserva archivos y puede tener varias copias del servidor a la vez, así que SQLite no sirve. No había datos reales que convertir, y mantener las dos bases duplicaría cada consulta.

Los cambios se hacen de uno en uno, como antes, para que lo que se comprueba siga siendo cierto al guardarlo. Leer no espera. Si algún día hay demasiados cambios a la vez, este es el primer sitio que mirar.

## 052 · Los archivos, fuera de la base de datos (2026-12-26)

La base gratuita solo tiene 1 GB. El servidor no los reparte: comprueba el permiso y da una dirección que caduca. GummiHub no envía su sesión a esa dirección.

Un archivo se apunta como sobrante antes de subirlo y deja de serlo al publicarse. Si algo falla a medias, la limpieza diaria lo borra.

## 053 · Copias propias (2026-12-26)

`pg_dump` tendría que ser de la misma versión que la base, y en Vercel no se puede instalar. El servidor escribe las tablas con `COPY`, una huella y la lista de imágenes. Una prueba falla si se añade una tabla y no se decide si va en la copia.

Restaurar cambia de sitio lo que había en lugar de borrarlo.

## 054 · Vercel, en una pieza aparte (2026-12-26)

`apps/vercel` solo arranca el servidor de `apps/server`, que no sabe nada de Vercel. Su soporte de Rust está en beta: si falla, `gumminet serve` funciona en cualquier VPS con los mismos datos.

## 055 · Una herramienta de Rust sin nombre de sistema (2026-12-26)

`rust-toolchain.toml` pedía la de Windows, que en Linux no existe. Vercel compila en Linux. En Windows, `stable` sigue siendo la misma si `rustup` se instaló con la opción normal.

## 056 · Los archivos, en Neon por ahora (2026-12-26)

La persona titular prefiere no dar una tarjeta, y Cloudflare R2 puede pedirla. El almacén de Neon da 5 GB sin ella, está junto a la base de datos y no añade otra cuenta.

**Su límite son las descargas**: 5 GB al mes, compartidos con la base de datos. Al pasarlos se detiene todo hasta el mes siguiente. Basta para imágenes y pruebas, no para repartir mods en público: serían unas 100 descargas de un mod de 50 MB. Hay que elegir otro antes de abrirla (065). Cambiar solo exige copiar los archivos y otras claves.

## 057 · Una nave de bloques (2026-12-26)

La persona titular eligió entre dos tandas de propuestas. El logotipo es una nave montada con cubos, con dibujo y letras propias, sin fuentes ni material de Kingdom Hearts. Los originales están en `assets/brand`. Por debajo de 48 píxeles se usa una nave con menos cubos, porque la completa no se distingue.

Las capturas del repositorio usan un juego simulado y mods inventados. En un equipo real, la portada muestra las imágenes que Steam guarda en él. GummiHub no las reparte, así que tampoco pueden salir en las capturas.

## 058 · GPL-3.0 (2026-12-26)

Quien reparta una versión modificada tiene que publicar su código. Encaja con las licencias de las dependencias, que comprueba `cargo-deny`. Quien solo ponga en marcha un servidor modificado, sin repartirlo, no está obligado: eso lo exigiría la AGPL.

## 059 · README en inglés y documentación en dos idiomas (2026-12-26)

El README que abre GitHub está en inglés, porque la comunidad de mods lo usa, y enlaza arriba con el español. `docs` está en español y `docs/en` en inglés, con las mismas páginas. Si no coinciden, vale la española.

## 060 · El servidor y la aplicación miran dentro con el mismo código (2026-12-26)

Leer PAK, ZIP y manifiestos sale de `crates/library` a `crates/contents`, que también funciona en Linux. Así el servidor rechaza lo mismo que GummiHub no instalaría, y ambos reconocen un mod por la misma huella. Una prueba comprueba que coinciden.

## 061 · Los mods se suben al almacén y se comprueban después (2026-12-26)

Vercel admite 4,5 MB por petición, así que el archivo no puede pasar por el servidor. Este da una dirección firmada para un tamaño exacto y, al terminar, lee lo subido. Hasta entonces la versión no existe para nadie más. Lo que no llega a comprobarse se borra al día siguiente.

Los límites (200 MB, 50 MB para quien empieza y tres cuartos del espacio) son para el plan gratuito. Con otro almacén se pueden subir.

## 062 · El análisis, en el equipo de quien revisa (2026-12-26)

Un antivirus en el servidor exigiría otra máquina de pago o enviar los mods a un tercero. El de Windows ya está en el equipo de quien revisa. Si no se puede usar, GummiHub lo dice en lugar de darlo por limpio.

La confirmación de haberlo probado es la palabra de quien revisa: el servidor no puede comprobarla, solo exigirla y anotar quién aprobó.

## 063 · Avisar sin saber quién tiene qué (2026-12-26)

Para avisar de un mod dañino, el servidor publica la lista entera de huellas y cada GummiHub compara. La alternativa, preguntar por los mods propios, diría al servidor qué tiene cada persona. La lista sobrevive a restaurar una copia anterior.

## 064 · Segundo factor con una aplicación de códigos (2026-12-26)

TOTP funciona sin correo, SMS ni otro servicio. Se añade `qrcode` para dibujar el código en la aplicación, y `hmac` y `sha1` en el servidor porque el estándar los usa. Las cuentas con papel anteriores a este cambio no pueden usarlo hasta activarlo.

El servidor guarda la clave de forma que se puede leer, porque la necesita. Cifrarla con otra guardada al lado protegería poco.

## 065 · Los mods, en un almacén aparte (2026-12-26)

El plan gratuito de Neon no da para repartir mods (056). Una opción es un servidor propio en casa con un túnel de Cloudflare. Es posible, así que los mods revisados pueden ir a otro almacén. Las imágenes, las copias y la cuarentena siguen donde estaban, y sin configurarlo no cambia nada.

- **Un túnel no necesita IP pública**, porque sale desde casa. Cloudflare gratis [corta cada envío en 100 MB](https://developers.cloudflare.com/support/troubleshooting/http-status-codes/4xx-client-error/error-413/), así que el servidor manda los archivos grandes en partes de 64 MiB.
- **Cloudflare puede limitar** una cuenta gratuita que reparta sobre todo archivos grandes. [Sus condiciones](https://www.cloudflare.com/service-specific-terms-application-services/) no dan una cifra.
- **Si se apaga la casa, no hay descargas**, pero lo demás funciona. Lo pendiente de borrar allí espera y la copia diaria se hace igual.
- **Hace falta un programa que hable S3.** MinIO ya no se mantiene en su edición gratuita. [Garage](https://garagehq.deuxfleurs.fr/documentation/reference-manual/s3-compatibility/) sí, aunque avisa de que un solo equipo no protege de perder el disco.

Otras opciones sin tarjeta: Tigris (5 GB) y las publicaciones de GitHub, cuyas normas permiten frenar un uso excesivo. Cambiar de una a otra es copiar los archivos y poner otras claves.

## 066 · La red es un proveedor más (2026-12-26)

Un mod de la red se guarda con su código y el número de versión, como uno de GitHub con su proyecto y su etiqueta. Así usa la misma cola, las mismas comprobaciones y la misma forma de volver atrás.

La interfaz manda un código, no una dirección. El servidor dice en ese momento qué archivo, tamaño y huella le corresponden. Un mod retirado deja de instalarse aunque la lista de la pantalla sea vieja.

Que esté revisado no salta ningún paso: el código sigue pidiendo permiso.

## 067 · Las versiones nuevas, sin preguntar por las propias (2026-12-26)

Como con los avisos (063), el servidor da la lista entera de versiones y cada GummiHub compara. Los mods que solo se encuentran con su código no están en ella, para no revelarlos: se actualizan desde su ficha. La respuesta puede ocupar 4 MB, unos miles de mods. Si se acerca, habrá que pedirla por partes.

## 068 · El servidor dice dónde está cada mod de un perfil (2026-12-26)

Al pedir un perfil por su código, el servidor compara las huellas con las versiones aprobadas y corrige la procedencia. Funciona aunque quien lo compartió tuviera el mod por otra vía o mintiera, y se recalcula cada vez. Un mod sin listar solo se señala si el perfil ya llevaba su código.

## 069 · Los mods, en Explorar y no en Comunidad (2026-12-26)

Había dos sitios para buscar mods. Los de la red pasan a ser lo primero de Explorar. GitHub y los catálogos siguen en otras pestañas hasta la fase 13.

## 070 · Una sola red, encendida desde el principio (2026-12-26)

La dirección va dentro de GummiHub y no se pregunta. Se puede apagar en Ajustes, y entonces no sale ninguna petición hacia ella. Está encendida sin preguntar porque es de donde vienen los mods. No hace falta cuenta, y lo único que se pide sin que la persona haga nada es la lista de mods dañinos, sin decir cuáles tiene.

Si alguien tenía otra dirección guardada, se ignora junto con su sesión: esa cuenta no es de esta red.

## 071 · Los orígenes ajenos dependen del papel (2026-12-26)

GitHub y los catálogos se conservan porque el equipo de revisión los usa para traer mods. GummiHub recuerda si el servidor dijo que la cuenta revisa, y sin eso rechaza esas acciones, no solo las oculta. Quien modifique su copia puede saltárselo y solo se afecta a sí mismo: lo que se reparte lo decide el servidor.

Los mods que ya se instalaron desde allí se quedan. Quitarlos rompería perfiles que funcionan.

## 072 · La web, dentro del servidor y sin JavaScript (2026-12-26)

Otro proyecto web tendría que pedir los datos al servidor, y habría que mantener y publicar dos cosas. Las páginas son pocas y solo se leen, así que las escribe el mismo servidor.

Se añade `maud`, que comprueba el HTML al compilar y neutraliza todo texto de las personas. Hacerlo a mano en cada sitio es como se cuelan los ataques. Como segunda barrera, las páginas prohíben cualquier _script_.

La web no da el archivo de los mods. Fuera de GummiHub nadie comprobaría su huella ni pediría permiso para el código.

## 073 · Avisar de la versión nueva, sin instalarla (2026-12-27)

Una actualización automática segura necesita una clave de firma que alguien tiene que guardar y no perder: quien la robe puede instalar lo que quiera a todo el mundo. Para la beta basta con avisar. El número lo da el servidor de la red y la dirección de descarga está fija en el programa, así que un número falso solo llevaría a la web oficial.

## 074 · Publicar en dos pasos (2026-12-27)

El flujo compila y deja un borrador, y una persona publica. La parte que ejecuta código del proyecto no puede escribir en el repositorio, y la que puede escribir no ejecuta código del proyecto. La procedencia la firma GitHub, sin claves propias.

## 075 · Las normas y la privacidad, en la web (2026-12-27)

Las escribe el servidor, como lo demás, y GummiHub las enlaza al crear una cuenta. Dicen lo que el código hace hoy, y hay que cambiarlas a la vez. La persona titular aprobó los textos el 2026-12-27 y eligió como contacto el formulario privado de GitHub. Las incidencias no valen, porque son públicas. Si hace falta otro nombre que `arugerdev`, se pone en `GUMMINET_RESPONSIBLE` y no queda en el repositorio.

## 076 · Una corrección de `tao` antes de que se publique (2026-12-27)

GummiHub se quedaba vivo y sin ventanas al cerrarlo desde otro programa. `tao`, la librería de ventanas de Tauri, tiene una ventana invisible que mueve la aplicación. Si otro programa pide cerrarse a esa ventana, desaparece, y al cerrar después la visible nadie termina el proceso. Se repite siempre siguiendo esos dos pasos.

`tao` ya [ignora ese aviso](https://github.com/tauri-apps/tao/pull/1485), pero no hay una versión publicada con el arreglo. Se usa ese cambio exacto, fijado por su identificador. Terminar el proceso por nuestra cuenta dejaría rota la ventana visible en el primer paso. Al salir una versión posterior a la 0.38.0 se quitan el parche de `Cargo.toml` y el permiso de `deny.toml`.

## 077 · El almacén de los mods, en casa (2026-12-27)

Se elige el servidor en casa de la decisión 065, con Garage y un túnel. Lo instala `deploy/mods-store.sh`, que comprueba la huella de Garage porque su web no publica ninguna. Los dos programas no pueden conectarse a los demás equipos de la casa, por si alguien entrara en ellos.

La velocidad depende de la conexión de casa. Si se queda corta, cambiar de almacén es copiar los archivos y poner otras claves.

## 078 · UE4SS llega solo (2026-12-27)

Buscar un cargador en GitHub era el paso más difícil de usar un mod con código. Ahora se descarga al aceptar el primero que lo necesita. La versión y su SHA-256 están fijados en el programa, para que aceptar un mod no signifique ejecutar lo que se publique después en otra página. Consecuencia: actualizar UE4SS requiere una versión nueva de GummiHub. Los ajustes para KH3 van dentro de GummiHub, porque [los publicados cierran el juego](codigo.md#por-qué-los-ajustes-son-de-gummihub). No contradice la [032](#032--sin-conexiones-automáticas-2026-12-25): solo ocurre tras una acción de la persona, nunca al abrir.

## 079 · Los amigos, en el juego (2026-12-27)

GummiMulti necesita la lista de amigos de GummiNet. GummiHub se la deja en un archivo al jugar, en lugar de darle la sesión: así el mod no puede actuar en nombre de la cuenta. Solo la recibe ese mod, por su `id`. Un permiso que cualquier mod pueda pedir se hará cuando haya otro que lo necesite. Consecuencia: la lista es la del momento de pulsar Jugar. No contradice la [032](#032--sin-conexiones-automáticas-2026-12-25). Está en [codigo.md](codigo.md#amigos-en-el-juego).

## 080 · Las invitaciones van por Steam (2026-12-27)

Para jugar juntos con GummiMulti hay que encontrarse. GummiNet solo da a cada persona la cuenta de Steam de sus amigos; la invitación va de un juego al otro por la red de Steam. Así no hay que preguntar al servidor cada pocos segundos, que gastaría su plan gratuito, y Steam garantiza quién llama. El mod no contesta a quien no está en la lista. Consecuencia: la red guarda un dato personal más, que solo ven los amigos y se borra a los 90 días sin jugar. Completa la [079](#079--los-amigos-en-el-juego-2026-12-27).

## 081 · Una biblioteca para cada juego (2026-12-28)

GummiHub se prepara para más juegos, aunque de momento solo conoce Kingdom Hearts III. Cada juego tendrá su propia biblioteca, con sus mods y sus perfiles, en lugar de compartir una sola: así nada de lo que ya hay se mueve ni se convierte, y un mod no puede acabar en un juego que no es el suyo. La biblioteca, las descargas, los perfiles de la nube y las publicaciones de la red llevan apuntado su juego; lo anterior queda como de Kingdom Hearts III. Lo propio de cada juego está en un adaptador de `gummi-games`. Consecuencias: una versión anterior de GummiHub no abre los datos que ya ha usado esta, y las versiones ya publicadas solo ven en la red lo de Kingdom Hearts III.

## 082 · Kingdom Hearts II con archivos completos y scripts (2026-12-28)

El segundo juego usa [Panacea y LuaBackend](kh15-25-steam.md), los cargadores que ya usa su comunidad, en lugar de uno propio: leen los mods desde una carpeta y no tocan los archivos del juego. GummiHub fija una versión de cada uno y la descarga solo cuando se pulsa un botón, porque son programas de otras personas. Se admiten los mods que sustituyen archivos enteros y los scripts; los que cambian partes de un archivo se rechazan con una explicación en vez de instalarse a medias. Se añade `serde-saphyr`, sin sus funciones de escritura, para leer los `mod.yml`: es la forma en que se publican estos mods, y limita lo que puede gastar un archivo malintencionado. Consecuencia: cada juego recuerda su biblioteca, y la red, los amigos y GummiForge no aparecen con este hasta que los conozcan.

## 083 · La colección 1.5+2.5 es un adaptador con cuatro juegos (2026-12-28)

[Kingdom Hearts, Re:Chain of Memories, Kingdom Hearts II y Birth by Sleep](kh15-25-steam.md) se instalan en la misma carpeta y usan los mismos cargadores, así que comparten el código y solo cambian los nombres. Cada uno conserva su biblioteca, pero en la carpeta solo hay mods de uno a la vez: así se sabe siempre qué hay puesto, y retirarlo todo sigue siendo un solo paso. Consecuencia: al pasar de un juego a otro hay que volver a copiar sus mods, y con cualquiera de los cuatro abierto no se cambia nada.

## 084 · 0.2 Birth by Sleep solo admite PAK (2026-12-28)

[Dream Drop Distance](kh28-steam.md) reutiliza lo hecho para 1.5+2.5. 0.2 Birth by Sleep comparte carpeta con él, pero es un juego de Unreal y tiene su propio adaptador, con la misma forma de colocar los PAK que Kingdom Hearts III. No se ofrece UE4SS porque no publica ajustes para este juego, y unos equivocados lo cierran al abrirse. Consecuencia: un mod con código se rechaza al añadirlo, en lugar de instalarse sin funcionar.

## 085 · Combinar los cambios sin extraer el juego (2026-12-28)

Para [combinar cambios](kh15-25-steam.md#mods-que-combinan-cambios), OpenKH extrae antes el juego entero, que en Kingdom Hearts II ocupa decenas de gigas. GummiHub lee de los paquetes solo los archivos que hacen falta, en el momento de jugar. Se escribe en Rust, en `gummi-mixing`, en lugar de incluir OpenKH, que necesita .NET: así no hay otro programa que instalar y los archivos dañados se rechazan como los demás. Se empieza por lo que más usan los mods publicados, y el resto se rechaza al añadirlo. De cada mod se guarda la receta y no el resultado, porque depende de los otros mods y de la versión del juego. Se añade `md-5`, porque los paquetes identifican así cada archivo. Consecuencia: si OpenKH añade tipos de cambio, hay que añadirlos también aquí.

## 086 · Cada perfil tiene sus propios mods (2026-12-29)

Antes, un mod descargado aparecía en todos los perfiles, apagado. La persona titular pidió lo que hace CurseForge: un mod se instala en el perfil que se elige y solo está ahí. Al abrir Explorar desde un perfil, todo va a ese; desde fuera, se pregunta. Los archivos repetidos se siguen guardando una sola vez. Al actualizar, cada perfil conserva los mods que tenía encendidos, y los que ninguno usaba quedan apagados en el perfil en uso para no perderlos.

## 087 · Los juegos de una colección se abren sin su menú (2026-12-29)

El menú de Square Enix permite entrar en un juego distinto del elegido, con los mods de otro. GummiHub [inicia directamente el programa del juego](kh15-25-steam.md#lanzamiento), que no lleva protección propia y comprueba la cuenta con Steam. Si Steam no está listo, se vuelve al menú. Consecuencia: Steam no interviene en la apertura, así que falta comprobar qué hace con la nube y el tiempo jugado.

## 088 · Logotipos y portadas oficiales, leídos del equipo (2026-12-29)

Las escenas dibujadas no recordaban a Kingdom Hearts y se quitan. El selector y las portadas usan las ilustraciones oficiales que ya tiene el equipo: las de la caché de Steam y las del menú de 1.5+2.5, dentro de `Image\Mare.pkg`. Se leen en el momento y no se copian ni se distribuyen, como en la [037](#037--las-ilustraciones-del-juego-no-se-incluyen-2026-12-26). Se añade `png` para recortarlas. Consecuencia: los dos juegos de 2.8 comparten logotipo, y sin los juegos instalados se ve un icono.

## Pendientes de la persona titular

- Red oficial: antes de abrirla, confirmar con alguien que conozca la ley qué nombre tiene que salir en la privacidad y decidir quién más revisa.
- Registrar GummiHub en Nexus Mods y en GameBanana, si se quiere descargar desde ahí.
- Identificador definitivo de la aplicación. Ahora es `dev.gummihub.launcher`. Cambiarlo después de publicar movería la carpeta de datos.
- Decidir si el instalador se firma. Sin firma, Windows avisa al abrirlo.
