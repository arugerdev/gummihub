[English](CONTRIBUTING.md) · **Español**

# Contribuir

1. Abre una incidencia antes de un cambio grande, para acordar el enfoque.
2. Trabaja en una rama de tu fork y envía una pull request pequeña, con un solo propósito.
3. Ejecuta las comprobaciones del [README](README.es.md#comprobaciones). La CI repite las mismas.

## Criterios

- La lógica vive en Rust. La interfaz pide acciones y muestra resultados: no envía rutas, SQL ni comandos.
- Los datos externos (Steam, paquetes, archivos elegidos) pueden estar dañados o ser hostiles. Devuelve un error explicado, nunca un pánico.
- Código e identificadores en inglés. Los comentarios explican decisiones o riesgos, no lo que ya dice el código.
- Todo texto visible va en `apps/desktop/src/i18n`, en español y en inglés.
- Prueba riesgos reales con carpetas temporales y archivos sintéticos. No buscamos un porcentaje de cobertura.
- La documentación está en español (`docs`) y en inglés (`docs/en`). Si cambias una, cambia la otra. Si no dominas uno de los dos idiomas, dilo en la pull request y te ayudamos.
- Un permiso nuevo de Tauri o una dependencia nueva necesita un motivo en la pull request.

## Qué no se acepta en el repositorio

Archivos del juego, material extraído de él, mods de terceros sin autorización, credenciales, partidas guardadas o rutas personales. Usa datos sintéticos en pruebas e incidencias.

El multijugador está fuera del alcance de GummiHub 1.0.

Lo que aportas se publica con la [licencia del proyecto](LICENSE), GPL-3.0.
