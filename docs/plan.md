[English](en/plan.md) · **Español**

# Plan

Criterios del [encargo](encargo.md) con la evidencia disponible. «Simulado» significa carpetas temporales sintéticas o respuestas simuladas en la interfaz. «Real» significa probado en un equipo con Steam.

## Fase 0 · Entorno y repositorio

- [x] Workspace, formato, lint y comprobación de tipos.
- [ ] Un clon limpio compila siguiendo el README.
- [x] CI básica escrita, con permisos de solo lectura y acciones fijadas por revisión. **Sin ejecutar**: necesita el repositorio remoto.
- [x] Normas de contribución, seguridad y conducta, y plantillas.
- [x] Titular, nombre, licencia, contactos y responsables. Decididos en la fase 10B.
- [x] En GitHub: `main` protegida (sin push directo, CI obligatoria, aprobación de la persona titular para cambios de otras, que se renueva si cambia el código), avisos privados de vulnerabilidades y aprobación para ejecutar la CI de personas externas. Mientras haya una sola persona manteniendo el proyecto, sus propios cambios pasan la CI pero no una revisión independiente: GitHub no deja aprobarse a uno mismo.

## Fase 1 · Escritorio y detección

Evidencia del 2026-12-25, en Windows 11 con WebView2 159:

| Criterio                                | Evidencia                                                                                                                                                               |
| --------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| La aplicación abre                      | **Real.** Con la política de contenido de producción y sin errores en consola.                                                                                          |
| Identifica KH3 o explica su estado      | **Real:** Steam, dos bibliotecas y la primera descarga en curso, con la carpeta vacía. **Simulado:** los demás estados del motor, y los textos de todos en la interfaz. |
| Permite elegir ruta                     | **Real**, con el selector de Windows, una carpeta sintética, espacios y «ñ».                                                                                            |
| Guarda preferencias y revalida al abrir | **Real.** Carpeta e idioma se conservan al reiniciar. Al mover la carpeta lo explica y permite volver a la detección automática.                                        |
| Recuperación de ajustes dañados         | **Real.** Avisa, crea un archivo nuevo y conserva el anterior.                                                                                                          |
| Permisos de la interfaz                 | **Real.** Un comando no concedido queda denegado.                                                                                                                       |
| Tamaños de ventana                      | **Simulado:** 1120×700, 853×480 (1280×720 al 150 %) y 640×420.                                                                                                          |

Sin comprobar todavía:

- KH3 actualizándose y sin permisos de lectura.
- Escalado real de Windows, lector de pantalla y tema de contraste. Se revisaron foco visible, etiquetas y reglas de estilo, no el uso completo.
- Instalador, actualización y desinstalación. Pertenecen a la fase 10.

Limitación conocida: si se fuerza el cierre de GummiHub y se abre de nuevo en los segundos siguientes, WebView2 puede seguir ocupado y la ventana no aparece. Basta con volver a abrirla. Conviene mostrar un aviso antes de publicar.

## Fase 2 · GummiCore y lanzamiento

Evidencia del 2026-12-25:

| Criterio                          | Evidencia                                                                                                                                    |
| --------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| Lanzar por Steam con KH3 validado | **Real.** «Jugar» abrió KH3, la ventana pasó a «El juego está abierto» y, al cerrarlo, volvió a «Jugar».                                     |
| La carpeta del juego no se altera | **Real.** Tras lanzar, lo único nuevo era `.gummihub\lock`.                                                                                  |
| Planificación reversible          | **Simulado.** Alternar dos perfiles y el juego original deja los archivos idénticos y conserva los ajenos.                                   |
| Bloqueo                           | **Simulado.** Una segunda operación sobre la misma instalación se rechaza.                                                                   |
| Recuperación                      | **Simulado.** El proceso se mata en cada punto de un cambio, y otra vez en cada punto de la recuperación. Siempre vuelve al estado anterior. |
| Recuperación desde la ventana     | **Real**, con una carpeta sintética: aviso, conflicto con un archivo ajeno y restauración.                                                   |
| Revisión independiente            | 19 defectos confirmados y corregidos, con pruebas para los del motor.                                                                        |

Sin comprobar todavía:

- Un segundo lanzamiento real. La prueba se hizo antes de las correcciones de la revisión, que cambiaron cómo se mantiene el bloqueo mientras Steam arranca.
- Steam configurado para abrirse como administrador.
- Corte de luz real y disco lleno.
- Una actualización de Steam en curso con el juego ya instalado.

## Fase 3 · Mods locales y perfiles

Evidencia del 2026-12-25. Todos los mods de prueba son PAK sintéticos:

| Criterio                                 | Evidencia                                                                                                                                      |
| ---------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| Importar un PAK                          | **Real**, con el selector de Windows: varios a la vez, y rechazo explicado de uno falso y otro de un Unreal más nuevo. El juego no se toca.    |
| Activar, ordenar, actualizar y retirar   | **Simulado**, con una carpeta de juego sintética: automatizado de principio a fin, y en la aplicación real salvo ordenar y desinstalar.        |
| Alternar entre perfil y juego sin mods   | **Simulado.** Los archivos del juego y los ajenos quedan idénticos byte a byte.                                                                |
| Incorporar un mod instalado a mano       | **Simulado.** Se copia a la biblioteca y pasa a depender del perfil.                                                                           |
| Perfiles con versiones distintas         | **Simulado.** Cada perfil instala la suya, también tras mover la biblioteca a otra carpeta.                                                    |
| Aviso antes de escribir en el juego real | **Real.** «Jugar» muestra los cambios y pide confirmación. Se canceló y la carpeta quedó igual.                                                |
| Revisión independiente                   | Dos rondas: 29 avisos confirmados, algunos repetidos entre revisores, todos corregidos. Los principales se han repetido en la aplicación real. |

Sin comprobar todavía:

- **Ningún mod se ha cargado en el juego.** Falta confirmar que KH3 lee `~GummiHub` y qué mod gana cuando dos coinciden.
- «Jugar» y «Jugar sin mods» hasta abrir el juego con esta versión de GummiHub.
- Mover la biblioteca entre discos distintos. Dentro del mismo, y con la carpeta desaparecida, sí se ha probado.
- El aviso de que Steam todavía puede estar abriendo el juego.
- Un disco de juego en exFAT, donde ordenar mods los copia en vez de renombrarlos.
- Bibliotecas con cientos de mods.

Fuera de esta fase: archivos comprimidos, cargadores, Lua y C++ (fase 5). Exportar y comparar perfiles se hizo en la fase 4.

## Fase 4 · Perfiles y GummiPacks

Evidencia del 2026-12-25. Todo con mods y carpetas de juego sintéticos:

| Criterio                                  | Evidencia                                                                                                                                                       |
| ----------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Conviven perfiles con versiones distintas | **Simulado.** Actualizar un mod en un perfil no cambia el otro, y la comparación muestra la diferencia.                                                         |
| Reproducir en otra biblioteca             | **Simulado**, en la aplicación real con dos carpetas de datos: exportar, importar, añadir los archivos y aplicar. Los PAK instalados tienen las mismas huellas. |
| Detectar ausentes                         | **Simulado.** Se listan con nombre y tamaño, impiden jugar con ese perfil y no se acepta otra versión en su lugar.                                              |
| Detectar alterados                        | **Simulado.** Un solo bit cambiado se detecta al importar y al comprobar el perfil.                                                                             |
| Restaurar un estado anterior              | **Simulado.** Vuelven mods, versiones y orden, y se guarda el estado que había.                                                                                 |
| Actualizar una biblioteca de la fase 3    | **Real**, con la biblioteca de pruebas anterior. Conserva perfiles, mods y orden.                                                                               |
| Formato publicado                         | El ejemplo y una exportación real cumplen el esquema.                                                                                                           |
| Revisión independiente                    | 8 defectos distintos confirmados, todos corregidos, con pruebas para los del motor.                                                                             |

Sin comprobar todavía:

- **Ningún mod se ha cargado en el juego**, como en la fase 3.
- Compartir un perfil entre dos equipos distintos.
- Perfiles con cientos de mods o con varios GB de archivos por comprobar.

Fuera de esta fase: dependencias, restricciones y configuraciones (fase 5), enlaces de descarga (fase 7) y sincronización (fase 9).

## Fase 5 · ZIP, UE4SS, código, dependencias y partidas

Evidencia del 2026-12-25. Todo con mods, juego y partidas sintéticos, en una carpeta aparte:

| Criterio              | Evidencia                                                                                                                                              |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Archivos comprimidos  | **Simulado**, en la aplicación real: seis archivos a la vez, tres correctos y tres rechazados con su motivo. Los peligrosos no dejan nada en el disco. |
| UE4SS, Lua y C++      | **Simulado.** Se separan, se instalan en su sitio y se retiran sin dejar código. Un UE4SS incluido en otro mod no sustituye al que se usa.             |
| Consentimiento        | **Simulado.** Ninguna versión con código llega al juego sin aceptarla.                                                                                 |
| Prioridades           | **Simulado.** `mods.txt` sigue el orden del perfil y las dependencias, con `Keybinds` al final.                                                        |
| Dependencias          | **Simulado.** Ausentes, versiones que no sirven, incompatibles, ciclos y código en el mismo sitio impiden jugar y se explican.                         |
| Copias de partidas    | **Simulado.** Copiar, avisar de una partida más reciente, restaurar y deshacer. Una restauración que falla no toca las partidas.                       |
| Limitaciones visibles | En la aplicación y en [codigo.md](codigo.md) y [partidas.md](partidas.md).                                                                             |

La revisión independiente señaló 27 problemas y confirmó 26. Uno está repetido. Se corrigieron todos los confirmados. El más grave podía borrar un UE4SS instalado a mano después de elegir conservarlo. Los defectos del motor más graves tienen prueba.

Sin comprobar todavía:

- **UE4SS y los mods con código dentro del juego.** Nadie ha confirmado que la versión 4 funcione con la compilación actual.
- Copiar y restaurar partidas reales, y cómo responde Steam Cloud.
- El aviso de código ajeno junto a UE4SS se ha probado en el motor, no en pantalla.
- ZIP de varios GB.

Fuera de esta fase: RAR y 7z, mods Blueprint, partidas por perfil, crear manifiestos (se hizo en la fase 6) y descargar UE4SS o dependencias (fase 7).

## Fase 6 · GummiForge

Evidencia del 2026-12-25. Todo con proyectos, juego y biblioteca sintéticos:

| Criterio                                                | Evidencia                                                                                                                                                                                                                                                                         |
| ------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Crear, validar, empaquetar e instalar desde la terminal | **Simulado**, con el programa real y las tres plantillas. La de C++ pide antes la DLL, que compila su autor.                                                                                                                                                                      |
| Lo mismo desde la aplicación                            | **Simulado**, en la aplicación real, incluidos los cuadros de Windows para elegir carpeta y archivo.                                                                                                                                                                              |
| Mismo resultado                                         | El paquete creado en la aplicación y el de la terminal tienen el mismo SHA-256. Al importar los dos solo hay un mod.                                                                                                                                                              |
| Paquete reproducible                                    | Dos proyectos iguales, en carpetas distintas y creados en otro orden, dan el mismo ZIP byte a byte.                                                                                                                                                                               |
| PAK correcto                                            | Idéntico byte a byte al que crea [repak](https://github.com/trumank/repak), una herramienta independiente.                                                                                                                                                                        |
| Diagnósticos con ruta y solución                        | Los errores habituales tienen prueba, en español y en inglés.                                                                                                                                                                                                                     |
| Simulación                                              | Instala y retira con el motor real en una carpeta de pruebas, y comprueba que no queda nada.                                                                                                                                                                                      |
| Sin tocar el código del launcher                        | La [guía](gummiforge.md) incluye la especificación pública del paquete.                                                                                                                                                                                                           |
| Revisión independiente                                  | Confirmó sus 32 hallazgos, varios repetidos. Una segunda revisión, solo de las correcciones, encontró 11 más. Todos están corregidos. Los más graves borraban partes de la descripción al guardarla, confundían el proyecto abierto o instalaban código que no iba en el paquete. |

Sin comprobar todavía:

- **Ningún paquete se ha cargado en el juego.**
- Las reglas sobre recursos de Unreal, con archivos reales de KH3.
- Que UE4SS inicie las plantillas de Lua y C++.
- Que otra persona siga la guía sin ayuda.
- Proyectos de varios GB, y el mismo paquete creado en dos equipos distintos.

Fuera de esta fase: publicar o descargar mods (fase 7), compilar código y preparar recursos de Unreal.

## Fase 7 · Proveedores y descargas

Evidencia del 2026-12-26. Todo con un GitHub, un catálogo y archivos falsos servidos en el propio equipo:

| Criterio                   | Evidencia                                                                                       |
| -------------------------- | ----------------------------------------------------------------------------------------------- |
| Buscar y descargar         | **Simulado**, en la aplicación real: búsqueda, publicaciones, catálogo, descarga e importación. |
| Pausa, cortes y reintentos | **Simulado.** Sigue donde estaba tras una pausa y tras un corte a mitad del archivo.            |
| Archivo alterado           | **Simulado.** Si el SHA-256 no coincide, se borra, se explica y el perfil sigue como estaba.    |
| Actualizar                 | **Simulado.** Conserva la versión anterior y guarda antes el estado del perfil.                 |
| Origen y seguridad         | Pruebas del motor: direcciones locales, redirecciones, tamaños y páginas en lugar de archivos.  |
| Nexus Mods y GameBanana    | Solo su página. El motivo y las fuentes, en [descargas](descargas.md).                          |
| Revisión independiente     | Sus hallazgos están corregidos. Los de pantalla se resolvieron al rehacer la interfaz.          |

Sin comprobar todavía:

- **Una descarga real desde GitHub.**
- Servidores lentos, proxy de empresa y archivos de varios GB.
- El aviso de que otra ventana ya está descargando se ha probado en el motor, no en pantalla.

Fuera de esta fase: descargar de Nexus Mods o GameBanana.

## Interfaz nueva

Pedida por la persona titular el 2026-12-26. Las razones están en las [decisiones 036 a 039](decisiones.md). Comprobado en la aplicación real, con datos sintéticos:

| Criterio                        | Evidencia                                                                                                                                                                                   |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Recorridos                      | Perfiles, añadir mods, aceptar código, explorar, descargar, actualizar, comparar, compartir e importar un perfil, restaurar una partida, crear un mod y ajustes, sin errores en la consola. |
| Teclado                         | El orden es lógico y el foco vuelve a su sitio al cerrar menús y diálogos. Las flechas funcionan en menús, pestañas y buscador.                                                             |
| Contraste                       | Ningún texto activo por debajo de 4,5:1 en Mis perfiles, un perfil, Explorar, Descargas y Ajustes, en los dos temas.                                                                        |
| Texto grande y ventana estrecha | Revisados a la vista. A 620 píxeles la barra lateral se reduce a iconos.                                                                                                                    |
| Idiomas                         | Español en todo el recorrido. En inglés solo se han visto Ajustes y Mis perfiles.                                                                                                           |

Sin comprobar todavía:

- **Un lector de pantalla real** y el modo de contraste alto de Windows.
- El texto sobre la ilustración de Inicio, cuyo contraste depende de la imagen.
- Pulsar «Jugar» en la interfaz nueva: abriría el juego.

## Fase 8 · GummiNet

Evidencia del 2026-12-26. Un servidor de verdad en el propio equipo, usado desde la aplicación real con cuentas inventadas. Funcionamiento y límites, en [GummiNet](gumminet.md):

| Criterio                     | Evidencia                                                                                                                                                        |
| ---------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Publicar, aprobar e importar | Una persona publica, otra aprueba y una tercera, con otra carpeta de datos, abre el código e importa. Ve qué le falta y de dónde se descarga.                    |
| Versiones                    | La nueva parte de la anterior, con su texto e imágenes. Se puede cancelar mientras está en revisión.                                                             |
| Participar                   | Favoritos, «Lo uso», valoración, comentarios, seguir, amistad, bloqueo, avisos, capturas y desafíos.                                                             |
| Moderar                      | Rechazo con motivo, denuncia, suspensión, papeles y registro. Las pruebas del servidor cubren que nadie decida sobre lo suyo ni haga lo que su papel no permite. |
| Retirar                      | El código deja de funcionar, el autor recibe el motivo y los perfiles importados siguen.                                                                         |
| Cuentas                      | Crear, entrar, clave equivocada, recuperar, cambiar contraseña y salir. Al salir no queda la sesión en Windows.                                                  |
| Interfaz                     | Teclado, contraste mínimo de 4,5:1 en los dos temas y 620 píxeles, sin errores en la consola. Con el servidor caído se explica y se puede reintentar.            |

Sin comprobar todavía:

- **Un servidor en internet**, detrás de un proxy con HTTPS, y con muchas personas a la vez.
- Los textos en inglés de Comunidad, en pantalla, salvo Mi cuenta y Nube.
- Una revisión de seguridad independiente del servidor. Conviene antes de abrirlo al público.

## Fase 9 · GummiCloud

Evidencia del 2026-12-26, con dos aplicaciones reales a la vez, cada una con su carpeta de datos como si fuera otro equipo, y un servidor en el propio equipo. Funcionamiento en [GummiCloud](gummicloud.md):

| Criterio                    | Evidencia                                                                                                                                                                                         |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Dos equipos sincronizan     | Un perfil y los ajustes pasan de uno a otro en las dos direcciones. Al recibir un perfil se guarda un punto de restauración y se ve qué archivos faltan.                                          |
| Resuelven un conflicto      | Con cambios en los dos lados no se toca ninguno y se muestran las diferencias. Probadas las tres salidas: conservar los dos, usar el de este equipo y usar el de la nube.                         |
| Funcionan sin conexión      | Con el servidor parado los perfiles se cambian igual y quedan pendientes. Al volver, se envían.                                                                                                   |
| Recuperación del servidor   | Copia con el servidor en marcha, borrado de una cuenta y restauración. Vuelve todo menos la cuenta borrada. Se rechaza una copia dañada y restaurar con el servidor en marcha.                    |
| Exportar y borrar la cuenta | La exportación crea su carpeta con los datos y las imágenes. El borrado exige la contraseña, y después no se puede entrar. Una prueba comprueba que no quedan publicaciones, comentarios ni nube. |
| Conservación                | El servidor la aplica al arrancar y cada día. Una prueba comprueba lo que caduca y lo que se queda.                                                                                               |
| Interfaz                    | Teclado, contraste mínimo de 4,5:1 en los dos temas, 620 píxeles y las pantallas nuevas en inglés.                                                                                                |

Sin comprobar todavía:

- **Dos ordenadores distintos** y un servidor en internet.
- Una revisión de seguridad independiente, pendiente desde la fase 8.

## Fase 10 · Servidor de la red oficial

Las fases 10 a 14 son las de [la red oficial](red-oficial.md#plan), que sustituyen al final del encargo.

Evidencia del 2026-12-26, en un equipo, con PostgreSQL 17 y un almacén de prueba que comprueba las firmas como S3:

| Criterio            | Evidencia                                                                                                                                                               |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Rust en Vercel      | `vercel build`, sin cuenta, crea la función, las rutas y la tarea diaria. El programa responde en Linux.                                                                |
| PostgreSQL          | Todas las pruebas del servidor, cada una con sus propias tablas. Con dos servidores a la vez sobre los mismos datos, los límites se cumplen entre los dos.              |
| Archivos aparte     | Una imagen no se ve antes de aprobarse, su dirección temporal no sirve para otra y desaparece al borrar la cuenta. GummiHub la muestra sin enviar su sesión al almacén. |
| Copias              | Copia diaria en el almacén y copia completa en una carpeta. Se rechaza una dañada. Restaurar con 12 clientes leyendo y escribiendo no dio ningún error.                 |
| Conexiones cifradas | Con Neon y Amazon S3 reales y claves inventadas, la conexión se cifra y rechazan la clave. No se acepta un certificado que no sea de confianza.                         |
| Aplicación          | Dos aplicaciones reales sincronizan, publican una captura, la moderan, la ven y vuelven a entrar tras restaurar.                                                        |

En internet, desde el mismo día: el servidor responde en `gummihub.aruger.dev`, cerrado al público, con base de datos y archivos en Neon. Qué se ha comprobado y qué falta está en la [guía](despliegue-red.md#6-qué-se-ha-comprobado).

## Fase 10B · Identidad y repositorio público

Va antes de subir el código a GitHub, y nada se sube hasta que la persona titular lo apruebe.

- [x] Identidad: logotipo, icono de la aplicación, cabecera e imagen para compartir. Dos tandas de propuestas; eligió la nave de bloques.
- [x] Datos del repositorio: `arugerdev/gummihub`, GPL-3.0 y avisos privados por GitHub.
- [x] README visual en español e inglés, con capturas reales sin material del juego, estado y hoja de ruta.
- [x] Documentación en español e inglés, enlazada entre sí.
- [x] Revisión de claves, rutas personales, enlaces y licencias de las dependencias.
- [x] Aprobación, primer commit y subida.
- [x] En GitHub: avisos privados de vulnerabilidades, `main` protegida e imagen para compartir.

## Fase 11 · Mods en la red

- [x] Ficha de cada mod y envío desde GummiHub, con autoría, permiso y dependencias.
- [x] Comprobación automática, la misma en el servidor y en la aplicación.
- [x] Cuarentena y revisión, con el antivirus de Windows.
- [x] Mods con código solo de personas autorizadas.
- [x] Retirada urgente, con aviso a quien lo tenga.
- [x] Verificación en dos pasos, obligatoria para revisar y administrar.
- [x] Puesto en el servidor de internet el 2026-12-27, cerrado al público.

Evidencia del 2026-12-26, en un equipo, con PostgreSQL 17, un almacén de prueba que comprueba las firmas como S3, un juego simulado y mods inventados. Dos aplicaciones reales a la vez, una de quien envía y otra de quien administra:

| Criterio             | Evidencia                                                                                                                             |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Envío                | Un ZIP llega al almacén sin pasar por el servidor y sin enviarle la sesión. Uno con un programa se rechaza antes de salir del equipo. |
| Cuarentena           | Nadie más lo ve hasta aprobarlo. Quien revisa lo descarga aparte, Windows lo analiza y pasa a su biblioteca solo si lo pide.          |
| Aprobación           | No se puede aprobar sin confirmar las tres comprobaciones. Lo aprobado por su propio autor queda anotado aparte.                      |
| Código               | Sin autorización no se puede enviar. Con ella, el informe enseña el archivo y la línea que abre otros archivos.                       |
| Retirada urgente     | Deja de verse y la otra aplicación avisa al abrirla, con el motivo y la opción de desinstalarlo.                                      |
| Segundo factor       | Un papel no sirve hasta activarlo. Al volver a entrar se pide el código, y uno falso o repetido se rechaza.                           |
| Archivos manipulados | Pruebas automáticas: uno distinto del anunciado no se acepta, y uno alterado al descargarlo se borra.                                 |

Sin comprobar: archivos grandes en el almacén real, un mod que el antivirus detecte y códigos de una aplicación de móvil real.

A veces el proceso de GummiHub no terminaba al cerrar la ventana. La causa se encontró el 2026-12-27 y está en la [decisión 076](decisiones.md).

## Fase 12 · Explorar e instalar

- [x] Explorar se abre con los mods de la red, para buscarlos e instalarlos con un clic junto con lo que necesiten.
- [x] «Buscar novedades» y actualizar, sin decir al servidor qué tiene cada persona.
- [x] Un código trae un perfil y descarga solo todo lo que esté en la red.
- [x] Los mods revisados pueden guardarse en un almacén aparte, con su propio límite de espacio.
- [ ] Elegir y poner en marcha ese almacén. Lo decide la persona titular.
- [x] Puesto en el servidor de internet el 2026-12-27, cerrado al público.

Evidencia del 2026-12-26, en un equipo, con PostgreSQL 17, dos almacenes de prueba que comprueban las firmas como S3, un juego simulado y mods inventados. Dos aplicaciones reales a la vez:

| Criterio           | Evidencia                                                                                                                              |
| ------------------ | -------------------------------------------------------------------------------------------------------------------------------------- |
| Instalar           | Un clic trae el mod y el otro que necesita, y avisa de lo que no está en la red. Funciona sin cuenta.                                  |
| Código             | Un mod con código entra desactivado y pide permiso, aunque esté revisado.                                                              |
| Actualizar         | «Buscar novedades» encuentra la versión nueva. Al actualizar, la anterior se conserva.                                                 |
| Perfil por código  | En el segundo programa, tres mods se descargan y quedan activados sin hacer nada más. El que se retiró de la red se señala como falta. |
| Almacén aparte     | Un mod de 73 MB llega en dos partes al almacén de mods. Lo que está en cuarentena se queda en el otro.                                 |
| Almacén apagado    | Explorar funciona y la descarga reintenta. Al volver, sigue.                                                                           |
| Archivo manipulado | Uno cambiado dentro del almacén se rechaza y no entra en la biblioteca.                                                                |

Sin comprobar: un almacén en un servidor propio, un túnel de Cloudflare, y muchas descargas a la vez.

## Fase 13 · Una sola red y la web

- [x] GummiHub viene con la red oficial puesta. No pide ninguna dirección y se puede apagar en Ajustes.
- [x] GitHub, los enlaces y los catálogos quedan para el equipo de revisión.
- [x] Al importar un archivo propio se avisa de que nadie lo ha revisado.
- [x] «Crear mods» está oculto hasta activarlo en Ajustes.
- [x] El servidor muestra una web en español e inglés, con las fichas de los mods y el botón de descarga.
- [x] Puesto en el servidor de internet el 2026-12-27, cerrado al público.

Evidencia del 2026-12-26, en un equipo, con PostgreSQL 17, la aplicación real y mods inventados:

| Criterio         | Evidencia                                                                                                                                              |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Primer arranque  | Sin configurar nada, Explorar enseña los mods de la red y un clic instala uno con lo que necesita. Sin cuenta.                                         |
| Red apagada      | Explorar y Comunidad lo dicen y dejan encenderla. No se hace ninguna petición a la red.                                                                |
| Orígenes ajenos  | Sin cuenta no se ven, y pedirlos sin pasar por la pantalla se rechaza. Con una cuenta de administración aparecen y al quitarle el papel, no.           |
| Archivos propios | El aviso sale al añadir dos PAK.                                                                                                                       |
| Web              | Vista en ordenador y en ancho de móvil, con tema claro y oscuro. No enseña mods retirados, sin aprobar ni sin listar, ni ejecuta un título con código. |

El 2026-12-27 la web respondió en Vercel, en los dos idiomas y con la sesión de la persona titular. Sin ella no deja entrar.

Sin comprobar: la descarga del instalador, que entonces no estaba publicado.

## Fase 14 · Beta pública y 1.0

- [x] Un flujo compila el instalador al crear una etiqueta, firma su procedencia y lo deja en borrador.
- [x] El instalador incluye las licencias de todo lo que lleva dentro.
- [x] GummiHub avisa cuando hay una versión nueva. No se actualiza solo.
- [x] Instalar, actualizar encima y desinstalar conserva los datos.
- [x] Rendimiento medido en la compilación de distribución, con presupuestos.
- [x] La web tiene normas y texto de privacidad. La persona titular los aprobó el 2026-12-27, con GitHub como contacto.
- [x] Red abierta y primer instalador publicado (0.1.1), por decisión de la persona titular.
- [x] Un mod PAK comprobado dentro del juego. Faltan los mods con código y el orden entre dos mods.
- [ ] Otra persona, en otro equipo.
- [ ] Aceptación expresa de la versión 1.0.

Las medidas y el informe de aceptación están en [publicar una versión](lanzamiento.md). El flujo se ejecutó por primera vez con la etiqueta `v0.1.0`, que quedó en borrador. El multijugador queda fuera hasta aceptar la versión completa.

## Más juegos

- [x] Una biblioteca, unos perfiles y unas partidas para cada juego.
- [x] [Kingdom Hearts II](kh15-25-steam.md) con archivos completos y scripts. **Sin probar dentro del juego.**
- [x] Kingdom Hearts, Re:Chain of Memories y Birth by Sleep, igual. **Sin probar dentro de los juegos.**
- [x] [Dream Drop Distance y 0.2 Birth by Sleep](kh28-steam.md), este solo con PAK. **Sin probar con el juego.**
- [x] [Mods que combinan cambios](kh15-25-steam.md#mods-que-combinan-cambios) dentro de un archivo: textos, tablas y piezas. **Sin probar dentro del juego.**
