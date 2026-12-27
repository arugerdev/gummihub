[English](en/kh3-steam.md) · **Español**

# Kingdom Hearts III en Steam

## Detección

1. El registro de Windows indica dónde está Steam. Se acepta si allí existe `steam.exe`.
2. `steamapps\libraryfolders.vdf` enumera las bibliotecas. Las no accesibles se muestran como tales.
3. En cada biblioteca se lee `appmanifest_2552450.acf`. No se usa la lista `apps` del archivo anterior, porque puede ir por detrás de los manifiestos.
4. Si Steam da el juego por instalado, se comprueba que el ejecutable y el primer PAK existen, tienen contenido y se pueden abrir para lectura.

Una carpeta elegida a mano pasa por los pasos 3 y 4 sin depender de Steam.

## Lanzamiento y sesión

- Se inicia con `steam.exe -applaunch 2552450`, solo si la carpeta está en una biblioteca de ese Steam. Si Windows exige permisos de administrador para abrir Steam, se usa `steam://rungameid/2552450`.
- El juego está **abierto** si existe el proceso `KINGDOM HEARTS III.exe`. Está **iniciándose** si no existe pero Steam indica `RunningAppID` 2552450. Ese valor no cuenta si Steam está cerrado, porque puede quedar obsoleto.
- Si no se pueden leer los procesos, el estado es «desconocido» y no se permite cambiar archivos.

## Instalación terminada

Observado el 2026-12-25 con la compilación `14790811` y `StateFlags` 4:

- Rutas confirmadas: `KINGDOM HEARTS III\Binaries\Win64\KINGDOM HEARTS III.exe` y `KINGDOM HEARTS III\Content\Paks`.
- 140 PAK: bloque 0 con partes 1 a 7 y bloque 1 con partes 1 a 61, cada uno con su parche `_0_P`.
- `xinput1_3.dll` **viene con el juego**. No indica un cargador de mods.
- Primer lanzamiento: orden a las 17:23:31, componentes previos hasta las 17:25:34 y proceso a las 17:25:37.
- Al pedirle que se cierre, el juego pregunta «¿Salir del juego?» y espera respuesta.

## Mods dentro del juego

Observado el 2026-12-27 con la compilación `14790811` y GummiHub 0.1.0:

- El juego lee `~GummiHub`. Con el [GoA Randomizer](https://github.com/Water-and-Critic/KH3-Rando-GoA) 1.3.5, de 2022, el menú muestra su versión y la partida nueva empieza en su mapa. Es un PAK de la versión 3 del formato, sin cifrar.
- «Jugar sin mods» devuelve el juego original.
- Con ese mod, el juego guardó en la carpeta de cuenta con todo ceros. Las partidas de la cuenta no cambiaron, pero desde el juego parece que no están. Sus autores avisan de que puede borrarlas.

## Archivos PAK

Leído de la instalación real, sin modificarla, el 2026-12-25:

- Los PAK del juego son de la **versión 4** del formato y su índice está **cifrado**. No se puede saber qué archivos originales sustituye un mod.
- Los mods se colocan en `Content\Paks` o en cualquiera de sus subcarpetas. La costumbre es usar [`~mods`](https://www.nexusmods.com/kingdomhearts3/mods/4).
- Los nombres terminados en `_P` tienen prioridad sobre los demás ([Epic](https://dev.epicgames.com/community/learning/knowledge-base/D7nL/unreal-engine-primer-loading-content-and-pak-files-at-runtime)).
- Entre dos mods con `_P`, GummiHub supone que gana el nombre posterior por orden alfabético. Las [fuentes](https://buckminsterfullerene02.github.io/dev-guide/Basis/PakPatching.html) no coinciden para esta versión de Unreal. **Falta comprobarlo en el juego.**

## UE4SS y partidas

- Los destinos de UE4SS y los mods con código están en [codigo.md](codigo.md). GummiHub solo puede escribir en `~GummiHub`, `Binaries\Win64\ue4ss` y `Binaries\Win64\dwmapi.dll`.
- Lo que UE4SS deja en `ue4ss` (registros, ajustes) no hace nada sin su DLL, así que no se avisa de ello al jugar sin mods. Los scripts y las DLL ajenos sí se muestran.
- Las partidas están en [partidas.md](partidas.md).

## Primera descarga

Observado el mismo día, antes de terminar:

- Aplicación `2552450`, «KINGDOM HEARTS III + Re Mind (DLC)», carpeta `KINGDOM HEARTS III`, compilación de destino `14790811`.
- La carpeta final existe y está **vacía** durante la descarga. Los archivos se preparan en `steamapps\downloading\2552450`.
- El manifiesto tenía `StateFlags` 1026 y `BytesDownloaded` 0 con unos 67 GB ya reservados. Por eso un cero se trata como «sin dato» y no como 0 %.
- En la zona de preparación están `KINGDOM HEARTS III\Binaries\Win64\KINGDOM HEARTS III.exe` y `KINGDOM HEARTS III\Content\Paks\pakchunk0-WindowsNoEditor.pak`.

## Límites

- Valve no documenta `StateFlags`. Los valores proceden de referencias de la comunidad ([game-scanner](https://docs.rs/crate/game-scanner/1.0.0/source/src/steam/types.rs)). Se han visto en manifiestos reales 4 (instalado), 6 (actualización pendiente) y 1026 (descarga). El valor durante una actualización (1030) se deduce de este último; falta observarlo.
- No se comprueba la integridad de los archivos. Eso lo hace Steam.
- La lista de archivos originales corresponde a una sola compilación. Otra versión del juego puede mostrar archivos propios como no reconocidos.
