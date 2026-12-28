[English](en/release.md) · **Español**

# Publicar una versión

GitHub compila el instalador y deja un **borrador**. Nadie lo ve hasta que una persona lo prueba y lo publica.

## Pasos

1. En una propuesta, sube el número de versión en `Cargo.toml` y en `apps/desktop/package.json`. Tiene que ser el mismo.
2. Con la propuesta ya unida y en verde, crea la etiqueta desde `main`:

   ```powershell
   git tag v0.2.0
   ```

   ```powershell
   git push origin v0.2.0
   ```

3. El flujo `Release` comprueba que la etiqueta es la versión, compila, calcula la huella y firma la procedencia. No usa ninguna clave guardada.
4. En **Releases**, abre el borrador. Descarga el instalador, pruébalo y revisa las notas.
5. Publícalo.
6. Pon esa versión en `GUMMINET_APP_VERSION`, en Vercel, y vuelve a subir el servidor. La web enseña entonces la descarga y GummiHub avisa a quien tenga una anterior.

Para compilarlo en un equipo basta `pnpm build`. Deja el instalador en `target/release/bundle/nsis`.

## Comprobar un instalador

`SHA256SUMS.txt` dice la huella del archivo. La procedencia dice de qué código salió y qué flujo lo compiló:

```powershell
gh attestation verify GummiHub_0.2.0_x64-setup.exe --repo arugerdev/gummihub
```

Eso no demuestra que el programa sea inofensivo, solo de dónde viene.

**El instalador no lleva la firma de Windows.** Al abrirlo, Windows puede avisar de que no conoce al editor. Un certificado cuesta dinero cada año o exige que una entidad acepte el proyecto.

## Actualizaciones

GummiHub no se actualiza solo. Una vez por hora como mucho, al abrirse, pregunta a la red cuál es la última versión. Si es posterior, lo dice en Inicio y lleva a la página de descarga. Con la red apagada no pregunta. El instalador nuevo se pone encima y conserva los datos.

## Licencias

El instalador incluye `licences.txt`, con la licencia de GummiHub y las de todo lo que lleva dentro. Lo escribe `scripts/licences.mjs` y se abre desde Ajustes. Si algo no trae el texto de su licencia, la compilación se para.

## Rendimiento

Medido el 2026-12-27 con la compilación de distribución, en un Ryzen 5 5600G con 60 GB de memoria útil y disco SATA (Samsung 870 QVO), con una biblioteca de 100 mods inventados de 5 MB:

| Qué                                             | Medida             | Presupuesto                                      |
| ----------------------------------------------- | ------------------ | ------------------------------------------------ |
| Tamaño del instalador                           | 4,7 MB             | 15 MB                                            |
| Desde abrirlo hasta ver Inicio                  | 0,8 a 0,9 s        | 2 s                                              |
| Memoria en reposo, con los procesos de WebView2 | 212 MB             | 350 MB                                           |
| Procesador en reposo                            | 0,2 % de un núcleo | 1 %                                              |
| Importar 100 mods, 500 MB                       | 20 s               | El doble de lo que tarde el disco en escribirlos |
| Cambiar de un perfil de 50 mods a otro, 250 MB  | 7,4 a 7,9 s        | El doble de lo que tarde el disco en escribirlos |
| Aplicar un perfil que ya está puesto, 250 MB    | 0,4 s              | 1 s                                              |

Ese disco tarda unos 5 s en escribir 250 MB, así que casi todo el cambio de perfil es el disco. GummiHub espera a que cada archivo esté guardado de verdad para poder recuperarse de un corte.

El arranque se midió con el equipo ya encendido y el programa abierto antes. No es el primero tras encender. La medida de los perfiles se repite con:

```powershell
cargo test -p gummi-library --release -- --ignored --nocapture
```

## Informe de aceptación

Estado de lo que pide el [encargo](encargo.md) para la versión 1.0. **Todavía no se puede dar por aceptada.**

| Punto                      | Comprobado                                                                                                                                                                      | Falta                                                                                        |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| Instalación e interfaz     | Instalar, actualizar encima y desinstalar sin permisos de administrador, conservando los datos. Interfaz en los dos idiomas, con teclado y con escalado, durante el desarrollo. | Una cuenta que no sea de administración y la descarga desde GitHub, con el aviso de Windows. |
| KH3 en Steam               | Detección de la instalación real. Ausente, a medias, abierto y actualizado, con juegos simulados. Un mod PAK, puesto y quitado, visto dentro del juego.                         | Los mods con código y el orden entre dos mods, dentro del juego.                             |
| Cambios y recuperación     | Cambios repetidos, disco lleno, cierre inesperado y archivos ajenos, en carpetas de prueba.                                                                                     | Repetirlo en el juego real.                                                                  |
| Otra persona y otro equipo | Dos bibliotecas y dos cuentas en el mismo equipo.                                                                                                                               | **Que otra persona lo use en otro equipo.**                                                  |
| Red                        | Comunidad, revisión, nube y copias, con el servidor en local. La versión actual responde en internet, cerrada. Sin servidor, lo local funciona.                                 | Abrirla, usarla desde GummiHub por internet y recuperar allí una copia.                      |
| Repositorio                | Público, con licencia, documentación, rama protegida y flujo de publicación, probado con `v0.1.0`.                                                                              | Otra persona que revise.                                                                     |
| Rendimiento                | Medido, con presupuestos.                                                                                                                                                       | Un equipo modesto y el primer arranque tras encender.                                        |
| Incidencias                | Ninguna conocida de pérdida de datos. El cuelgue al cerrar está corregido ([076](decisiones.md)).                                                                               | Lo que salga de la beta.                                                                     |

El multijugador no se empieza hasta que la persona titular acepte esta versión de forma expresa.
