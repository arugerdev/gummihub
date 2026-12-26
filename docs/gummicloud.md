[English](en/gummicloud.md) · **Español**

# GummiCloud

Mantiene iguales los perfiles y los ajustes de GummiHub en varios equipos. Es opcional, usa la cuenta de [GummiNet](gumminet.md) y no hace nada hasta que la persona activa algo en Comunidad, Nube.

## Qué se envía

| Se envía                                                                      | No se envía                                                 |
| ----------------------------------------------------------------------------- | ----------------------------------------------------------- |
| De cada perfil activado, su [GummiPack](gummipack.md): mods activados y orden | Archivos de mods, partidas ni nada del juego                |
| El nombre del perfil, para reconocerlo en la nube                             | Portadas, puntos de restauración y mods desactivados        |
| Si se activa: idioma, aspecto y comportamiento de GummiHub                    | Carpetas del equipo, orígenes añadidos ni la imagen elegida |

Otras personas no pueden ver la nube de nadie, tampoco quien revisa o administra desde la aplicación. No está cifrada frente a quien mantiene el servidor, y la interfaz lo dice.

## Cuándo se sincroniza

Al abrir GummiHub, unos segundos después de un cambio, al entrar en Nube y con «Sincronizar ahora». Sin nada activado no se conecta por su cuenta.

Lo que llega cambia el perfil, no la carpeta del juego: eso ocurre al jugar, como siempre. Antes se guarda un punto de restauración. Si faltan archivos, el perfil lo indica y dice de dónde se descargan.

## Conflictos

Cada cambio en la nube recibe una revisión nueva, y el servidor solo acepta el siguiente si parte de la última. Cada equipo recuerda qué contenido y qué revisión tenía cuando estuvo al día.

| Aquí        | En la nube                    | Qué ocurre                                 |
| ----------- | ----------------------------- | ------------------------------------------ |
| Igual       | Igual                         | Nada                                       |
| Ha cambiado | Igual                         | Se envía                                   |
| Igual       | Ha cambiado                   | Se recibe, con punto de restauración       |
| Ha cambiado | Ha cambiado                   | **Conflicto**: decide la persona           |
| Igual       | Es más antiguo que lo de aquí | **Conflicto**: el servidor ha vuelto atrás |
| Existe      | Ya no está                    | Se avisa. Aquí no se borra nada            |
| No existe   | Existe                        | Aparece en «Solo en la nube», para traerlo |

En un conflicto se muestran las diferencias y se puede conservar los dos, usar el de este equipo o usar el de la nube. Con «Conservar los dos», lo de este equipo pasa a otro perfil. Hasta decidir, no cambia ninguno.

Solo se comparan los archivos y su orden. Cada equipo puede llamar al perfil de otra manera, y cambiar el nombre no se sincroniza.

Eliminar un perfil de un equipo no lo borra de la nube, y borrarlo de la nube no lo elimina de ningún equipo.

## Sin conexión

Los perfiles son siempre los del equipo. Si el servidor no responde, todo funciona igual y lo pendiente se marca hasta que se pueda enviar.

## Límites

100 elementos y 5 MiB por cuenta, 1 MiB por perfil y 400 cambios por hora.
