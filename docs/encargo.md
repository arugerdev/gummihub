[English](en/original-brief.md) · **Español**

# GummiHub · Encargo de desarrollo

> Encargo original del proyecto. La ruta de instalación es un ejemplo genérico.

Actúa como responsable técnico y desarrollador sénior de Rust. Quiero que construyas **GummiHub**, un launcher de escritorio de código abierto para gestionar Kingdom Hearts, sus mods y su comunidad. Lee el documento completo, inspecciona el entorno y **empieza a implementar la primera entrega en esta sesión**. El último apartado define qué debes dejar funcionando. Conserva este documento como referencia del proyecto.

## 1. Prioridad y límites

El primer juego compatible será **Kingdom Hearts III + Re Mind en Steam para Windows x64**. Mi instalación prevista es `D:\SteamLibrary\steamapps\common\KINGDOM HEARTS III`. Cuando iniciamos el proyecto seguía descargándose. No deduzcas que el juego está instalado porque exista el directorio. La aplicación debe funcionar sin juego, sin conexión y sin cuenta para las operaciones locales que no dependan de ellos.

Quiero terminar **todo GummiHub** antes de empezar GummiLink, el futuro mod cooperativo online. Esto incluye el motor, la interfaz, el gestor de mods, los perfiles, las herramientas de desarrollo, las descargas, los modpacks, la comunidad, la sincronización y la distribución pública. Una demo del launcher no basta.

**Hasta que yo acepte expresamente la versión completa, queda fuera de alcance cualquier trabajo de multijugador.** No hagas pruebas de conexión entre jugadores, prototipos de combate, análisis de memoria, plugins de juego, integración de lobbies ni pruebas con KH Arena. Tampoco crees módulos vacíos, botones desactivados o dependencias para GummiLink. Los servicios web de la comunidad sí pertenecen a GummiHub.

## 2. Producto e identidad

**GummiHub** será el nombre visible. La referencia a las naves Gummi inspira la idea de reunir piezas, personalizar una experiencia y compartirla. Usa una identidad gráfica original, con un símbolo modular reconocible a tamaño de icono, azul noche, cian, blanco y dorado reservado para acciones destacadas. Evita saturar la interfaz de brillos, tarjetas y decoración. No incluyas material extraído del juego en el repositorio.

Diseña primero para escritorio, en español, con textos externalizados e inglés antes de la versión estable. Admite escalado de Windows, teclado, foco visible, contraste legible y movimiento reducido. La ventana debe seguir siendo usable a 1280 × 720 y con escalado alto. Los estados de carga, error, ausencia de datos y recuperación forman parte del diseño.

| Vista | Tarea principal |
|---|---|
| Inicio | Ver el juego detectado, perfil activo, problemas pendientes y acciones «Jugar» y «Jugar sin mods». Explicar cualquier bloqueo. |
| Biblioteca | Detectar o localizar instalaciones, validar versión y cambiar de juego cuando exista otro adaptador real. |
| Mis mods | Importar, buscar, filtrar, activar, ordenar, actualizar, desinstalar y resolver conflictos. Incluir paquetes de texturas. |
| Perfiles | Crear, duplicar, comparar, renombrar, exportar, importar y restaurar configuraciones. |
| Explorar | Buscar mods y colecciones por juego, versión, autor, categoría, compatibilidad y origen. |
| Descargas | Mostrar cola, tamaño, progreso, origen, verificación, pausa, cancelación y reintento. |
| GummiForge | Crear y validar paquetes, revisar su contenido y preparar publicaciones. |
| Comunidad | Descubrir autores y perfiles públicos, compartir creaciones y gestionar publicaciones y denuncias. |
| Ajustes y diagnóstico | Rutas, idioma, actualizaciones, privacidad, copias, registros y recuperación. |

Implementa cada vista cuando tenga una función real. El flujo cotidiano debe ser corto. Abro GummiHub, selecciono un perfil y juego. Si algo falla, debo entender qué ha pasado, qué archivos están afectados y cómo volver a un estado conocido.

## 3. Arquitectura y estilo de ingeniería

Usa **Rust estable, edición 2024**, un workspace de Cargo y un monorepositorio. Propongo **Tauri 2, React y TypeScript estricto** para la aplicación, **SQLite** para estado local y, cuando corresponda, **Axum y PostgreSQL** para los servicios web. Usa una sola herramienta de paquetes de frontend y versiona los archivos de bloqueo. Comprueba las versiones compatibles antes de fijarlas. Documenta cualquier cambio relevante de stack con un motivo concreto.

Elige un **monolito modular** para el cliente y, en su momento, otro para el servidor. No conviertas cada módulo en un servicio. Las responsabilidades previstas son las siguientes. Extrae crates cuando exista una frontera real de dependencias, pruebas o reutilización.

| Área | Responsabilidad |
|---|---|
| GummiCore | Modelo, reglas, casos de uso, planes de cambio, validación y recuperación. Sin dependencia de Tauri ni de React. |
| Adaptadores de juego | Detección, verificación, capacidades, destinos permitidos y lanzamiento por plataforma. KH3 Steam será el primero. |
| Almacenamiento | SQLite con migraciones, biblioteca de artefactos, configuraciones y diario de operaciones. |
| GummiPacks | Manifiestos versionados, resolución de dependencias, bloqueo de versiones e intercambio. |
| Proveedores | Importación local, enlaces autorizados, catálogo propio y conectores externos. |
| Desktop | Interfaz, comandos Tauri pequeños y tipados, eventos de progreso y presentación de errores. |
| GummiForge | CLI y herramientas visuales de autor que reutilizan el mismo validador del motor. |
| GummiNet y GummiCloud | Comunidad, publicación, moderación y sincronización opcional de perfiles. |

Estructura orientativa al crecer, sin generar directorios vacíos al inicio.

```text
apps/desktop/             React y host Tauri en src-tauri/
apps/forge/               CLI para autores
apps/server/              API de comunidad y sincronización
crates/gummi-core/        dominio y casos de uso
crates/games/             adaptador KH3 Steam
crates/storage/           persistencia y recuperación
crates/packages/          manifiestos, resolución y empaquetado
crates/providers/         fuentes y descargas
docs/                     decisiones, formatos, contribución y operación
.github/                  revisiones, incidencias y automatización
```

### Rust con encapsulación y composición

- Aplica la parte útil de la POO en Rust. Mantén invariantes en tipos con campos privados y constructores validados. Usa métodos para comportamientos, enums para estados excluyentes, tipos distintos para identificadores y composición para compartir comportamiento.
- Usa traits en fronteras variables, por ejemplo un proveedor de descargas o un adaptador de juego. Introduce despacho dinámico solo donde haga falta. Evita jerarquías artificiales, factorías repetitivas, getters innecesarios, repositorios genéricos y capas que se limiten a reenviar llamadas.
- Prefiere código seguro, ownership claro y errores tipados en la biblioteca. Añade contexto en los límites de la aplicación. Evita pánicos ante datos externos. Cualquier uso de unsafe requiere justificación y revisión específica.
- Mantén la lógica de negocio en Rust. La interfaz solicita acciones por identificador y representa resultados. No expongas al frontend comandos arbitrarios de shell, SQL ni escritura libre en el sistema de archivos. Restringe las capacidades de Tauri por ventana.
- Evita bloquear la interfaz con operaciones de disco, hash, extracción o red. Limita la concurrencia, permite cancelar en puntos seguros y mide antes de optimizar. No mantengas bloqueos mientras esperas a la red.
- Quiero código conciso y mantenible. Nombres e identificadores en inglés. Comentarios escasos para decisiones, invariantes o riesgos difíciles de deducir. Elimina código muerto, abstracciones especulativas, mensajes genéricos, documentación de relleno y ejemplos ficticios en producción.

## 4. Contratos que el motor debe garantizar

### Instalación y lanzamiento

Detecta Steam y sus bibliotecas, consulta los manifiestos correspondientes y contrasta la ruta con los archivos reales. Admite bibliotecas alternativas y selección manual. Verifica los datos específicos de KH3 con la instalación real antes de habilitar escrituras. No incrustes mi ruta como valor universal. Distingue ausencia, descarga incompleta, instalación válida, actualización, permisos insuficientes y versión sin verificar.

Lanza mediante Steam. Antes de cambiar el estado desplegado, comprueba que el juego no está en ejecución ni actualizándose. Ten en cuenta que el proceso que abre Steam puede terminar antes de arrancar el juego. No restaures archivos hasta confirmar que la sesión ha terminado. Si no puedes determinarlo, conserva el diario y ofrece recuperación segura.

### Biblioteca, perfiles y versiones

Mantén la biblioteca fuera de la carpeta del juego. Separa archivos descargados, contenido validado, estado desplegado, caché y copias. Permite elegir la ubicación. Identifica los artefactos por hash SHA-256 y evita duplicarlos. Conserva versiones antiguas mientras algún perfil o restauración dependa de ellas.

Un perfil define juego, versión objetivo, mods habilitados, prioridades y ajustes. Distingue las preferencias editables del archivo de bloqueo que fija versiones exactas, origen, identificadores de archivos y hashes. Mantén el estado realmente instalado por separado. Cambiar una preferencia no debe modificar la instalación inmediatamente.

Modelo lógico mínimo a medida que se necesite: instalación, artefacto, versión de mod, perfil, entrada de perfil, resolución bloqueada, despliegue, archivo gestionado, copia de seguridad y operación pendiente. Usa migraciones compatibles con actualizaciones reales. Conserva rutas de Windows sin asumir que todos los nombres son UTF-8.

### Despliegue reversible y modo vanilla

1. Calcula un plan de cambios y muestra altas, sustituciones, conflictos, archivos desconocidos y espacio requerido antes de escribir.
2. Bloquea operaciones simultáneas sobre la misma instalación. Valida destinos, permisos, espacio y hashes. Registra el estado previo y guarda las copias necesarias antes de cada modificación.
3. Prepara los archivos en una zona temporal del volumen de destino. Empieza con copias controladas. Considera enlaces solo cuando no puedan alterar la biblioteca ni romper el aislamiento entre perfiles.
4. Aplica cambios con un diario persistente. Una transacción SQLite no revierte por sí sola el sistema de archivos. Tras una interrupción, reconcilia el diario con el disco antes de permitir otro despliegue.
5. Verifica el resultado y registra la propiedad de cada archivo. Si otro programa lo modificó, conserva la versión externa y solicita una resolución explícita. No borres por extensión ni vacíes carpetas completas.
6. Para jugar sin mods, revierte únicamente los cambios gestionados. Detecta mods externos y cargadores residuales conocidos. Si no puedes confirmar un estado limpio, muestra la incertidumbre antes de lanzar. Ofrece importación o copia reversible con consentimiento.

Las partidas guardadas requieren un tratamiento independiente. Empieza con copias verificables y restauración explícita. El aislamiento por perfil solo se habilitará después de validar rutas, cierre del juego y comportamiento con Steam Cloud. Nunca sobrescribas silenciosamente una partida más reciente.

### Mods y seguridad

- Empieza por archivos PAK y paquetes de texturas. Añade ZIP y después otros formatos según demanda. Para UE4SS, diferencia el cargador compartido de los mods Lua y C++. Detecta versiones incompatibles y evita que varios paquetes sustituyan el cargador entre sí.
- Valida rutas y contenido antes de extraer. Rechaza escapes de directorio, rutas absolutas, nombres reservados de Windows, flujos alternativos y redirecciones por enlaces o puntos de reanálisis. Limita entradas, tamaño expandido y uso de disco. Comprueba duplicados y colisiones por mayúsculas.
- Distingue datos de código ejecutable. Identifica scripts, DLL y cargadores con claridad, muestra procedencia y pide consentimiento informado antes de habilitarlos. Nunca ejecutes instaladores o scripts de un paquete durante su importación. Un hash comprueba integridad, no autoría ni inocuidad.
- Detecta dependencias ausentes, ciclos, restricciones incompatibles y destinos duplicados. Diferencia colisiones comprobadas de posibles conflictos internos entre PAK. No prometas detectar todos los conflictos ni ordenar contenido que el juego no permita controlar.
- Actualizar debe ser reversible. Conserva el perfil anterior si falla la descarga, la validación o el despliegue. Prueba los cambios de versión del juego antes de declarar compatibles los cargadores.

### Intercambio, comunidad y herramientas

**GummiPacks.** Define un formato JSON con versión de esquema, identificador estable, juego, restricciones, dependencias, orden, configuraciones permitidas y referencias a artefactos. Publica el esquema, un ejemplo original y reglas de migración. El formato compartido no debe contener rutas personales, credenciales ni partidas. Por defecto comparte referencias y hashes. Incluye archivos solo cuando su distribución esté autorizada. Si falta una fuente, permite localizar el archivo y verificarlo sin sustituir la versión a escondidas.

**Descargas.** Implementa primero el proveedor local. Añade cola persistente, cancelación, verificación, reintentos limitados y reanudación cuando el servidor la soporte. Antes de integrar Nexus Mods revisa su API, autenticación, permisos, límites y modalidades de descarga vigentes. Admite abrir la página oficial e importar manualmente cuando proceda. No dependas de scraping ni redistribuyas archivos ajenos sin permiso.

**GummiForge.** La CLI y la interfaz deben permitir crear un manifiesto, validar estructura y compatibilidad declarada, inspeccionar conflictos, generar un paquete reproducible y simular su instalación en un directorio de pruebas. Ofrece plantillas originales, especificación pública y diagnósticos con ruta y solución. Un autor externo debe poder producir un paquete válido sin tocar el código del launcher.

**GummiNet.** Implementa cuentas opcionales, perfiles públicos voluntarios, seguimiento de autores, amistades, catálogo con búsqueda, versiones, capturas, favoritos, valoraciones, comentarios, notificaciones y códigos de intercambio. Incluye estadísticas voluntarias, capturas y desafíos comunitarios sin integración con el proceso del juego. Define permisos para autores, revisores y administradores. Las publicaciones pasan por validación, cuarentena y revisión previa. Incluye denuncias, retirada de versiones, bloqueo, auditoría y límites de abuso. Separa revisión de código del repositorio y moderación de contenidos.

**GummiCloud.** Sincroniza configuraciones y manifiestos de perfiles con consentimiento. Guarda credenciales en el almacén seguro del sistema. Usa revisiones para detectar ediciones concurrentes y permite comparar o duplicar las dos versiones. El modo local sigue funcionando si cae el servicio. Incluye exportación y borrado de cuenta, política de conservación y copias del servidor con restauración comprobada. No sincronices partidas ni archivos comerciales en esta función.

## 5. Código abierto y revisión

El objetivo es un repositorio público al que cualquiera pueda contribuir mediante forks y pull requests. Si no existe un repositorio, prepara uno local en una carpeta dedicada. No publiques bajo una cuenta ajena, elijas una organización ni contrates infraestructura sin autorización. Antes de abrirlo al público, confirma conmigo titular, nombre disponible y licencia. Propongo MIT o Apache-2.0 para el código propio. Comprueba las licencias de las dependencias y trata los recursos gráficos por separado.

- Incluye README con instrucciones reproducibles para Windows, CONTRIBUTING, SECURITY con canal privado de reporte, código de conducta, plantillas breves de incidencias y PR, y responsables reales en CODEOWNERS cuando se conozcan.
- Protege la rama principal contra pushes directos y fuerza revisiones independientes, comprobaciones correctas y renovación de aprobaciones cuando cambie el código. Exige revisión del responsable correspondiente para cambios en despliegue, actualizaciones, credenciales, automatización o permisos. Documenta los ajustes remotos pendientes sin presentarlos como activos.
- Ejecuta CI con privilegios mínimos, acciones fijadas por revisión y sin secretos para aportaciones externas. No ejecutes código de PR externas con permisos de publicación. Revisa cambios de dependencias y licencias. Separa compilación, aprobación y firma de versiones.
- Distribuye versiones etiquetadas, con notas de cambios, sumas de verificación, instalador y actualizaciones firmadas. Protege las claves fuera del repositorio. Prueba instalación limpia, actualización, recuperación y desinstalación preservando partidas y datos personales.
- Excluye binarios del juego, mods de terceros sin autorización, archivos generados, datos privados, rutas personales y secretos. Este documento contiene mi ruta local. Sustitúyela por un ejemplo genérico antes de incluirlo en un repositorio público.

## 6. Plan de ejecución

Trabaja por entregas verticales utilizables. Cada fase debe poder demostrarse con datos propios o archivos de prueba legítimos. Mantén un registro breve de decisiones y una lista de criterios cumplidos con evidencia. Avanza en tareas independientes si la instalación, una credencial o un servicio externo bloquean una comprobación.

| Fase | Entrega | Criterio para cerrarla |
|---|---|---|
| 0 | Entorno y repositorio | Un clon limpio permite compilar con instrucciones documentadas. Hay CI básica y reglas de contribución. |
| 1 | Escritorio y detección | La aplicación abre, identifica KH3 o explica su estado, permite elegir ruta, guarda preferencias y vuelve a comprobar al reiniciar. |
| 2 | GummiCore y lanzamiento | Se puede lanzar por Steam con instalación validada. Existe planificación reversible, bloqueo de sesión y recuperación probada en directorios temporales. |
| 3 | Mods y texturas | Importar, activar, desactivar, actualizar y retirar un PAK funciona. Se alterna entre un perfil modificado y vanilla sin perder archivos externos. |
| 4 | Perfiles y GummiPacks | Dos perfiles con versiones distintas conviven. Una exportación se reproduce en otra biblioteca y detecta archivos ausentes o alterados. |
| 5 | Compatibilidad avanzada | Se gestionan archivos comprimidos, UE4SS, Lua, C++, prioridades, dependencias y copias de partidas. Las limitaciones verificadas quedan visibles. |
| 6 | GummiForge | Un colaborador puede crear, validar, empaquetar e instalar contenido original desde CLI e interfaz con el mismo resultado. |
| 7 | Proveedores y descargas | Buscar, descargar o importar, verificar, cancelar, reanudar y actualizar es posible sin perder el perfil anterior. |
| 8 | GummiNet | Un autor publica, un revisor aprueba y otra persona descubre e importa un pack por código. Funcionan las acciones sociales, la moderación y la retirada. |
| 9 | GummiCloud | Dos equipos sincronizan perfiles, resuelven un conflicto y siguen funcionando offline. Se verifica la recuperación de una copia del servidor. |
| 10 | Beta pública y 1.0 | Se completa la matriz de aceptación en Windows real, se revisan las contribuciones, se distribuye una versión verificable y se corrigen los defectos bloqueantes. |

### Calidad sin exceso de pruebas

Prefiero pocas pruebas de alto valor. Prioriza una prueba de integración por riesgo real, con directorios temporales y paquetes sintéticos pequeños. No persigas porcentajes de cobertura ni generes pruebas repetitivas de getters, componentes visuales triviales o detalles de implementación.

Conserva casos de regresión para rutas peligrosas, recuperación de un despliegue interrumpido, preservación de archivos externos, reproducción de perfiles y rechazo de paquetes alterados. Añade comprobaciones de permisos cuando exista el servidor. Ejecuta formato, Clippy, pruebas relevantes, comprobación de tipos y compilación del frontend. Recorre manualmente los flujos visuales y registra resultados concretos.

### Aceptación final de GummiHub

La versión 1.0 necesita evidencias de todos estos puntos.

- [ ] Instalación, actualización y desinstalación comprobadas en Windows con cuenta estándar. Interfaz revisada en español e inglés, teclado, escalado y estados vacíos.
- [ ] KH3 Steam real probado con juego ausente, descarga parcial, juego cerrado, sesión activa y actualización. Lanzamiento vanilla y con mods comprobado dentro del juego.
- [ ] Cambio repetido entre perfiles, desactivación completa, falta de espacio, cierre inesperado y modificaciones externas sin pérdida de archivos ni partidas.
- [ ] Importación, descargas, gestión avanzada, GummiForge y modpacks validados por otra persona en un segundo equipo.
- [ ] Catálogo, comunidad, revisión, privacidad, sincronización y recuperación operativos. Las operaciones locales funcionan sin servidor.
- [ ] Repositorio público, licencia aprobada, documentación reproducible, protecciones reales de rama y flujo de publicación revisado.
- [ ] Rendimiento medido en compilación de distribución. Registrar equipo, tamaño de biblioteca, arranque en frío, memoria en reposo y tiempo de cambio de perfil. Fijar presupuestos razonados a partir de la primera medición y corregir regresiones.
- [ ] Sin incidencias abiertas de pérdida de datos, seguridad grave o bloqueo de flujos principales. Limitaciones menores documentadas y aceptadas. Sin funciones de relleno.
- [ ] Presentar informe de aceptación y esperar mi aprobación explícita para cerrar GummiHub. **No comenzar GummiLink automáticamente.**

## 7. Contexto futuro reservado

El objetivo posterior es cooperativo PvE para dos personas, cada una desde su casa con su PC, copia de Steam y cámara independiente. Prioridad futura para Limitcut, Data Battles y Yozora. La campaña completa quedará para una evaluación posterior. El mod sería de desarrollo propio, con C++ como candidato por su integración con Unreal. La arquitectura de red sigue sin decidirse.

La [ficha de KH Arena](https://www.nexusmods.com/kingdomhearts3/mods/2654) describe PvP, invitaciones de Steam, rollback y UE4SS. No conocemos su protocolo interno ni hemos verificado sincronización PvE. No copies sus archivos ni des por hecho que podemos usar los mismos servicios. Esta nota conserva el contexto para el futuro y no genera una tarea actual.

## 8. Primera instrucción ejecutable

Empieza ahora con la primera entrega de las fases 0 y 1. No respondas únicamente con otro plan.

1. Lee las instrucciones locales, revisa la carpeta actual, el estado de Git y las herramientas disponibles. Respeta cambios existentes. Si estás en una carpeta genérica, crea una subcarpeta `GummiHub`. No inicialices Git en el directorio del juego ni en una carpeta personal compartida.
2. Comprueba Rust estable, Cargo, herramientas de compilación de Windows, WebView2, Node y el gestor elegido. No cambies configuraciones globales innecesariamente. Si falta un requisito, indica cuál y avanza con lo que puedas compilar.
3. Crea el workspace mínimo, GummiCore, la aplicación Tauri con React y TypeScript, persistencia de ajustes y el primer adaptador de detección. Configura formato, lint, CI y una guía breve de ejecución. Evita generar el resto de la arquitectura antes de necesitarla.
4. Entrega una primera ventana cuidada con identidad GummiHub, navegación funcional entre Inicio y Ajustes, detección de Steam, selector de carpeta, resultado explicado y botón para volver a comprobar. Persiste la elección y vuelve a validarla al abrir. Si falta el juego, la ventana sigue siendo útil. No muestres estadísticas inventadas.
5. Toda lectura del juego en esta primera entrega será de solo lectura. No lances KH3, no instales mods, no cambies Steam, no descargues KH Arena ni escribas en la instalación. Comprueba el detector con una ruta vacía y una estructura temporal sintética. Distingue claramente lo validado con datos simulados de lo probado en la máquina.
6. Compila, ejecuta las comprobaciones pertinentes y abre la aplicación si el entorno lo permite. Revisa visualmente la ventana y corrige fallos. Si algo no se puede verificar, deja constancia precisa. No publiques todavía ni hagas push.
7. Termina con un resumen de lo implementado, ubicación, comandos exactos para ejecutar, resultados de comprobaciones, decisiones pendientes y siguiente entrega. Mantén actualizado el plan con evidencia. La primera sesión debe dejar software utilizable y una base pequeña que otro desarrollador pueda entender.
