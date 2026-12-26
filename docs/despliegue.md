[English](en/deployment.md) · **Español**

# Despliegue reversible

Cómo cambia GummiHub los archivos de un juego sin perder nada, aunque el proceso muera a mitad. El código está en `crates/deployment`; las reglas, en `crates/gummi-core/src/deployment.rs`.

Qué archivos se quieren en cada momento lo deciden los [perfiles](mods.md).

## Dónde se guarda

En la propia instalación, en `.gummihub`:

| Elemento        | Uso                                                                            |
| --------------- | ------------------------------------------------------------------------------ |
| `lock`          | Impide que dos ventanas trabajen a la vez. Windows lo libera si el proceso cae |
| `deployment.db` | Diario: operación en curso, archivos propios y originales guardados            |
| `staging`       | Copias comprobadas, listas para entrar                                         |
| `backup`        | Originales sustituidos                                                         |
| `preserved`     | Versiones ajenas que hubo que apartar. GummiHub nunca las borra                |

## Pasos

1. **Plan.** Compara lo deseado, lo que GummiHub puso y lo que hay en disco. Muestra altas, sustituciones, conflictos y espacio. No escribe.
2. **Preparación.** Copia los archivos nuevos a `staging` y comprueba su huella. Si el contenido ya está en la instalación con otro nombre, crea un segundo nombre para él (enlace físico) en vez de copiarlo.
3. **Anuncio.** Apunta en el diario todos los movimientos antes de hacer ninguno.
4. **Movimientos.** Solo cambia nombres dentro del mismo disco: el original va a `backup` y el nuevo ocupa su sitio.
5. **Verificación** del resultado.
6. **Confirmación** en el diario. Es el punto sin retorno: antes se deshace, después está hecho.
7. **Limpieza** de lo que sobra. Si falla, se repite la próxima vez.

Antes de los pasos 1 y 3 se comprueba que el juego no esté abierto y que Steam no esté cambiando sus archivos.

## Recuperación

Siempre vuelve al estado anterior. No necesita saber en qué paso se cortó: lo deduce de dónde está cada archivo, así que puede interrumpirse y repetirse. Mientras haya una operación a medias no se permite otra ni se inicia el juego.

## Archivos cambiados por otros

- Si un archivo propio ya no es como GummiHub lo dejó, se detiene y pregunta: conservarlo o continuar. Al continuar, la versión ajena va a `preserved`.
- Si alguien ya puso justo el contenido deseado, se adopta sin perder el original.
- Una copia de seguridad dañada o ausente se avisa antes de tocar nada.
- No se siguen enlaces, no se borra por extensión y solo se quitan carpetas vacías que creó GummiHub.

## Límites

- La protección ante un corte de luz depende de que el disco cumpla las órdenes de escritura. Las pruebas matan el proceso, no el equipo.
- El bloqueo solo lo respetan otras copias de GummiHub, no Steam ni otros gestores.
- Desinstalar el juego desde Steam puede dejar la carpeta `.gummihub`.
