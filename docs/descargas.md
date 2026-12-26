[English](en/downloads.md) · **Español**

# Orígenes y descargas

GummiHub busca y descarga mods con `crates/providers`. Solo se conecta para ello cuando la persona lo pide: al buscar, buscar novedades o descargar. En Ajustes se puede activar que busque novedades al abrirse, sin descargar nada. No hay cuentas, claves ni datos de uso.

## De dónde vienen los mods

| Origen                              | Qué hace GummiHub                                                                                          |
| ----------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Un archivo o una carpeta del equipo | Los importa. No necesita internet.                                                                         |
| La [red](gumminet.md#mods)          | Muestra los mods revisados y los instala con un clic, con lo que necesiten. No hace falta cuenta.          |
| GitHub                              | Busca proyectos, muestra sus publicaciones y descarga los ZIP y PAK. Usa la API pública, sin cuenta.       |
| Un [catálogo](catalogo.md)          | Muestra y descarga lo que publica alguien en un archivo JSON.                                              |
| Nexus Mods y GameBanana             | Abre la página en el navegador. La persona descarga el archivo y lo importa, y queda anotado de qué página |

**GitHub y los catálogos son para el equipo de revisión**, que los usa para traer mods a la red. Aparecen en Explorar al entrar con una cuenta que revisa o administra. Los mods que alguien instaló desde allí siguen funcionando, pero sin ese papel no reciben versiones nuevas. Lo que alguien importa de su equipo lleva el aviso de que nadie lo ha revisado.

De cada versión importada se guarda su origen: proveedor, proyecto, publicación, archivo y página. Se ve en los detalles de cada mod, al aceptar código y en los [perfiles compartidos](gummipack.md). Si solo lo afirma quien compartió un perfil, se indica.

### Por qué no se descarga de Nexus Mods

Revisado el 2026-12-25:

- Una aplicación pública tiene que registrarse antes en Nexus Mods. Las claves personales son para uso propio y pruebas ([uso aceptable de la API](https://help.nexusmods.com/article/114-api-acceptable-use-policy)).
- Las condiciones prohíben extraer datos de la web ([condiciones](https://help.nexusmods.com/article/18-terms-of-service)).
- El botón «Mod Manager Download» también necesita esa API y la cuenta de la persona.
- Límites: 20 000 peticiones al día y, después, 500 por hora.

Registrar GummiHub le corresponde a su titular. Hasta entonces se usa la importación manual, que las condiciones permiten.

En GameBanana, la instalación con un clic requiere un acuerdo, y su API actual no está documentada ([1-Click](https://gamebanana.com/wikis/1999)). Se trata igual.

### GitHub

- 60 peticiones por hora y por conexión. Al llegar al límite se explica y no se insiste.
- Una publicación marcada como de prueba no se ofrece como actualización.
- GitHub publica el SHA-256 de los archivos subidos desde junio de 2025. Si falta, se dice y solo se comprueba el tamaño.

## Qué pasa con una descarga

1. Se añade a la cola, guardada en `downloads.db`. Hay dos a la vez como máximo.
2. Se recibe en `downloads`, dentro de la biblioteca. Está separada de los mods ya comprobados.
3. Se comprueban el tamaño y el SHA-256 publicados. Si algo no coincide, se borra.
4. Se importa con las mismas reglas que un archivo elegido a mano: nada se ejecuta y el código pide permiso.
5. Se borra el archivo descargado. Si no se puede importar, se conserva hasta que la persona lo descarte.

Un SHA-256 correcto dice que es el archivo publicado. No dice quién lo hizo ni que sea seguro.

### Pausa, cortes y reintentos

- Pausar y cancelar hacen efecto al momento, aunque el servidor no responda.
- Si se corta la conexión hay hasta cinco reintentos, cada vez más espaciados. Si el servidor pide esperar más de un minuto, decide la persona.
- Al seguir se pide solo lo que falta. Si el servidor no sabe hacerlo, o el archivo ha cambiado, se empieza de nuevo.
- Al cerrar GummiHub, lo que estaba en marcha queda en pausa. No se reanuda solo.
- Con dos ventanas abiertas, solo la primera descarga.

### Actualizar sin perder lo anterior

«Buscar novedades» compara las versiones instaladas con las publicadas. Al actualizar, la versión nueva se añade junto a la anterior y antes se guarda el estado del perfil. Si falla la descarga, la comprobación o la importación, el perfil no cambia. Para volver atrás se elige la versión anterior en los detalles del mod o se restaura el estado en «Estados anteriores», dentro del perfil. El juego no cambia hasta pulsar «Jugar», y ese paso también es [reversible](despliegue.md).

Si no está claro qué archivo sustituye al instalado, se pregunta. Cuando una descarga trae varios mods, cada uno actualiza al que se llama igual, y los que estaban desactivados siguen así.

### Los mods de la red

- Se piden por su código. El servidor responde con la versión aprobada, su tamaño y su huella. Si se ha retirado, no se instala.
- Lo que un mod necesita se descarga antes, si está en la red y no se tiene. Lo demás se dice, para buscarlo a mano.
- «Buscar novedades» pide la lista entera de versiones y compara en el equipo: el servidor no sabe qué mods tiene cada persona. Los que solo se encuentran con su código se actualizan desde su ficha.
- Al volver a una versión anterior, no se ofrece otra vez la que se dejó.

### Perfiles compartidos

Al crear un perfil a partir de un código se descarga solo todo lo que esté en la red, y se dice antes cuánto ocupa. Quedan por conseguir los que no estén.

A un perfil incompleto se le puede descargar lo que falta de la red. El equipo de revisión, también de GitHub o de un catálogo si quien lo compartió lo indicó. Los demás pueden abrir la página y elegir el archivo a mano. Solo sirve el archivo exacto: con otra versión no se completa. El origen lo escribe quien comparte, así que se muestra para que la persona decida.

Lo descargado entra solo en el perfil que estaba en uso al pedirlo. Si después se cambia de perfil, espera a que la persona lo añada.

## Seguridad

- Solo `https`, con los certificados de Windows y su proxy.
- No se aceptan direcciones con usuario o contraseña, ni las que llevan al propio equipo o a la red local, tampoco tras una redirección. La excepción es un servidor de la comunidad en el propio equipo, para probar.
- El nombre de un archivo descargado no decide dónde se guarda.
- Las respuestas tienen un tamaño máximo. Una página web en lugar del archivo se rechaza.
- La interfaz no envía direcciones a Windows: pide abrir la página de un origen conocido.
- Los archivos no llevan la marca de internet de Windows. No protegería: el juego carga las DLL aunque la tengan. Lo que protege es aceptar el código antes de usarlo.

## Límites

- Ningún proveedor confirma que un mod funcione con la compilación actual del juego. «Probado» lo dice su autor.
- La categoría y las compilaciones probadas solo existen en los catálogos.
- La búsqueda en GitHub encuentra proyectos que mencionan Kingdom Hearts III, también los que no son mods.

Para probar sin internet, una compilación de desarrollo acepta `GUMMIHUB_GITHUB_API` con una dirección `http://127.0.0.1`. La versión publicada la ignora.
