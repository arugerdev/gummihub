[English](en/saves.md) · **Español**

# Copias de partidas

El código está en `crates/saves`. Las pantallas, en Ajustes.

## Dónde están

`Documentos\My Games\KINGDOM HEARTS III\Steam\<cuenta>\SaveGames`. La carpeta Documentos la indica Windows, así que sirve aunque esté en OneDrive o en otro disco. GummiHub solo mira las partidas de Steam. Las de la colección 1.5+2.5 están en [su página](kh15-25-steam.md#partidas), y las de 2.8, en [la suya](kh28-steam.md).

Cada partida está ligada a la cuenta de Steam de su carpeta. Hay jugadores que, al copiar partidas de otra cuenta o de Epic, vieron cómo el juego las daba por dañadas y las borraba. Por eso una copia **solo se restaura en la misma cuenta**.

## Copias

- Automáticas, antes de jugar con mods, si las partidas han cambiado. Se conservan las 10 últimas de cada cuenta. Si la copia falla, se pregunta antes de seguir.
- Manuales, desde Ajustes. GummiHub no las borra. Si lo mismo ya está en una automática, se hace otra, porque la automática caduca.
- Cada una es una carpeta normal en `saves`, junto a los ajustes, con `backup.json` (fecha, cuenta y huellas SHA-256) y `files`. Aparece en la lista cuando está completa y comprobada.
- No incluyen fotos ni presentaciones, que ocupan mucho y no son progreso.

## Restaurar

1. Se comprueba la copia entera.
2. Se muestra qué partida vuelve y a cuál sustituye, con las fechas. Si la actual es más reciente, se avisa.
3. Al confirmar, el juego tiene que estar cerrado y las partidas ser las mismas que se mostraron. Si no, no se toca nada.
4. Se guarda una copia de las actuales y después se sustituyen, una a una.

La copia que se está restaurando no caduca aunque la restauración falle. Las fechas que se muestran son las de cuando el juego guardó cada partida, también después de restaurarla.

Una partida que no está en la copia se queda como está. Restaurar nunca borra.

## Steam Cloud

Steam sincroniza la carpeta de la cuenta al abrir y al cerrar el juego. Valve no documenta cómo decide entre la nube y el equipo. Si pregunta después de restaurar, elige la partida de este equipo. Las copias están fuera de esa carpeta para que no se suban. Durante la restauración hay archivos `.gummihub` junto a las partidas, unos instantes; solo quedan si el equipo se apaga justo entonces.

## Límites

- **No se ha probado con partidas reales de Steam.** La ruta sale de la configuración pública de Steam y de lo que cuentan otros jugadores. En el equipo de desarrollo la carpeta de la cuenta existe, pero sin partidas.
- Hay casos conocidos en los que el juego usa una carpeta de cuenta con todo ceros. GummiHub la trata como otra cuenta y no mezcla partidas.
- No hay partidas separadas por perfil. Antes hay que comprobar cómo se comporta Steam Cloud.
