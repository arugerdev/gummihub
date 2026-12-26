//! Everything the command line says, in both languages.

use std::io;
use std::path::Path;

use gummi_core::{Language, Problem};
use gummi_forge::{Built, Draft, ForgeError, Item, explain_manifest};
use gummi_library::{ArrivalKind, Imported, LibraryError, PackageError, PakError, SourceError};

use crate::shelf::ShelfError;

#[derive(Clone, Copy)]
pub struct Texts(pub Language);

const HELP_ES: &str = "\
GummiForge: crea, comprueba y empaqueta mods para GummiHub.

Uso: gummiforge <orden> <carpeta o paquete> [opciones]

  new <carpeta>                   Crea un proyecto en una carpeta nueva o vacía
      --template content|lua|cpp    Qué contiene (content si no lo dices)
  describe <proyecto>             Muestra o cambia la descripción del mod
  check <proyecto>                Busca errores y dice cómo resolverlos
  conflicts <proyecto> <otros…>   Compara con otros proyectos, ZIP o PAK
  try <proyecto>                  Simula la instalación en una carpeta de pruebas
      --in <carpeta>                Deja el resultado ahí. Tiene que estar vacía
  build <proyecto>                Crea el ZIP para publicar, junto al proyecto
      -o, --output <archivo>        Lo guarda en ese archivo o carpeta
      --force                       Sustituye el que haya
  install <proyecto>              Lo añade a tu biblioteca de GummiHub

Descripción, en «new» y «describe»:
  --id <identificador>            Por ejemplo autora.espada-dorada
  --name <nombre>
  --version <número>              Por ejemplo 1.0.0
  --requires <id>@<versiones>     Un mod que necesita, por ejemplo autora.base@^2.0
  --incompatible <id>             Un mod con el que no funciona
  --forget <id>                   Lo quita de las dos listas

  --lang es|en                    Idioma de los mensajes y las plantillas
  -h, --help                      Esta ayuda
  -V                              Versión de GummiForge

«conflicts», «try» e «install» también aceptan un ZIP o PAK ya hecho.
Nada de esto ejecuta el mod ni toca la carpeta del juego.
La guía completa está en docs/gummiforge.md.";

const HELP_EN: &str = "\
GummiForge: creates, checks and packs mods for GummiHub.

Usage: gummiforge <command> <folder or package> [options]

  new <folder>                    Creates a project in a new or empty folder
      --template content|lua|cpp    What it has (content if you do not say)
  describe <project>              Shows or changes the description of the mod
  check <project>                 Finds errors and says how to solve them
  conflicts <project> <others…>   Compares with other projects, ZIPs or PAKs
  try <project>                   Simulates installing it in a test folder
      --in <folder>                 Leaves the result there. It has to be empty
  build <project>                 Creates the ZIP to publish, next to the project
      -o, --output <file>           Saves it in that file or folder
      --force                       Replaces the one that is there
  install <project>               Adds it to your GummiHub library

Description, in \"new\" and \"describe\":
  --id <id>                       Such as author.golden-sword
  --name <name>
  --version <number>              Such as 1.0.0
  --requires <id>@<versions>      A mod it needs, such as author.base@^2.0
  --incompatible <id>             A mod it does not work with
  --forget <id>                   Removes it from both lists

  --lang es|en                    Language of the messages and templates
  -h, --help                      This help
  -V                              Version of GummiForge

\"conflicts\", \"try\" and \"install\" also take a finished ZIP or PAK.
None of this runs the mod or touches the folder of the game.
The complete guide is in docs/en/gummiforge.md.";

impl Texts {
    fn say(self, spanish: impl Into<String>, english: impl Into<String>) -> String {
        match self.0 {
            Language::Spanish => spanish.into(),
            Language::English => english.into(),
        }
    }

    pub fn help(self) -> String {
        self.say(HELP_ES, HELP_EN)
    }

    pub fn see_help(self) -> String {
        self.say(
            "Escribe «gummiforge --help» para ver cómo se usa.",
            "Type \"gummiforge --help\" to see how to use it.",
        )
    }

    pub fn unknown_language(self, code: &str) -> String {
        self.say(
            format!("No conozco el idioma «{code}». Usa es o en."),
            format!("Unknown language \"{code}\". Use es or en."),
        )
    }

    pub fn unknown_command(self, command: &str) -> String {
        self.say(
            format!("No existe la orden «{command}»."),
            format!("There is no command \"{command}\"."),
        )
    }

    pub fn wrong_paths(self, command: &str) -> String {
        self.say(
            format!("A la orden «{command}» le falta o le sobra una carpeta o archivo."),
            format!("The command \"{command}\" lacks a folder or file, or has too many."),
        )
    }

    pub fn unknown_template(self, name: &str) -> String {
        self.say(
            format!("No existe la plantilla «{name}». Usa content, lua o cpp."),
            format!("There is no template \"{name}\". Use content, lua or cpp."),
        )
    }

    pub fn bad_requirement(self, text: &str) -> String {
        self.say(
            format!("«{text}» no dice las versiones. Escríbelo así: autora.base@^2.0"),
            format!("\"{text}\" does not say the versions. Write it like this: author.base@^2.0"),
        )
    }

    pub fn repeated_requirement(self, id: &str) -> String {
        self.say(
            format!("«{id}» está dos veces. Junta sus versiones: {id}@>=1.2,<3"),
            format!("\"{id}\" is there twice. Put its versions together: {id}@>=1.2,<3"),
        )
    }

    pub fn not_an_option(self, option: &str, command: &str) -> String {
        let hint = match (command, option) {
            ("build", "id" | "name" | "version" | "requires" | "incompatible") => self.say(
                " Cámbialo antes con «describe».",
                " Change it first with \"describe\".",
            ),
            _ => String::new(),
        };
        self.say(
            format!("«{command}» no usa la opción --{option}.{hint}"),
            format!("\"{command}\" does not use the option --{option}.{hint}"),
        )
    }

    pub fn created(self, folder: &Path) -> String {
        let folder = folder.display();
        self.say(
            format!("Proyecto creado en {folder}. El archivo LEEME.txt explica cómo seguir."),
            format!("Project created in {folder}. The README.txt file explains how to go on."),
        )
    }

    pub fn not_described(self) -> String {
        self.say(
            "Esta carpeta todavía no tiene descripción. Créala con «describe» y las opciones --id, --name y --version.",
            "This folder has no description yet. Create it with \"describe\" and the options --id, --name and --version.",
        )
    }

    pub fn description(self, draft: &Draft) -> String {
        let mut lines = vec![
            self.say(
                format!("Identificador: {}", draft.id),
                format!("Id: {}", draft.id),
            ),
            self.say(
                format!("Nombre: {}", draft.name),
                format!("Name: {}", draft.name),
            ),
            self.say(
                format!("Versión: {}", draft.version),
                format!("Version: {}", draft.version),
            ),
        ];
        for (id, range) in &draft.requires {
            lines.push(self.say(
                format!("Necesita: {id} ({range})"),
                format!("Needs: {id} ({range})"),
            ));
        }
        for id in &draft.incompatible {
            lines.push(self.say(
                format!("Incompatible con: {id}"),
                format!("Incompatible with: {id}"),
            ));
        }
        lines.join("\n")
    }

    pub fn has_errors(self) -> String {
        self.say(
            "El proyecto tiene errores que resolver antes de seguir.",
            "The project has errors to solve before going on.",
        )
    }

    pub fn contents(self) -> String {
        self.say("El paquete tendrá:", "The package will have:")
    }

    pub fn item(self, item: &Item) -> String {
        let size = self.size(item.size);
        let Some(count) = item.packed else {
            return format!("{}  ({size})", item.path);
        };
        let files = match count {
            1 => self.say("1 archivo", "1 file"),
            _ => self.say(format!("{count} archivos"), format!("{count} files")),
        };
        self.say(
            format!("{}  (se crea con {files}, {size})", item.path),
            format!("{}  (made with {files}, {size})", item.path),
        )
    }

    pub fn ready(self) -> String {
        self.say(
            "No hay errores. GummiForge no puede saber si el mod funciona dentro del juego: pruébalo.",
            "There are no errors. GummiForge cannot know whether the mod works in the game: try it.",
        )
    }

    pub fn more(self, count: usize) -> String {
        self.say(format!("y {count} más"), format!("and {count} more"))
    }

    pub fn no_conflicts(self) -> String {
        self.say(
            "No comparten archivos ni se declaran incompatibles. Aun así pueden afectar a lo mismo dentro del juego.",
            "They share no files and do not declare to be incompatible. They may still affect the same things in the game.",
        )
    }

    pub fn repeated(self, name: &str) -> String {
        self.say(
            format!("{name} está más de una vez, o hay otro mod con el mismo identificador. No pueden usarse a la vez y solo se ha comparado el último."),
            format!("{name} is there more than once, or there is another mod with the same id. They cannot be used at the same time, and only the last one was compared."),
        )
    }

    pub fn overlap(self, other: &str, count: usize) -> String {
        match count {
            1 => self.say(
                format!("Cambia un archivo que también cambia {other}:"),
                format!("It changes a file that {other} also changes:"),
            ),
            _ => self.say(
                format!("Cambia {count} archivos que también cambia {other}:"),
                format!("It changes {count} files that {other} also changes:"),
            ),
        }
    }

    pub fn overlap_solution(self) -> String {
        self.say(
            "Se pueden usar juntos, pero el juego solo tendrá en cuenta los del que esté más arriba en GummiHub.",
            "They can be used together, but the game will only use the ones of whichever is higher in GummiHub.",
        )
    }

    pub fn problem(self, problem: &Problem) -> String {
        match problem {
            Problem::NeedsLoader { name } => self.say(
                format!("{name} necesita UE4SS para funcionar."),
                format!("{name} needs UE4SS to work."),
            ),
            Problem::Requires {
                name,
                id,
                range,
                found: Some(found),
            } => self.say(
                format!("{name} necesita {id} en una versión {range}, y la que hay es {found}."),
                format!("{name} needs {id} in a version {range}, and the one here is {found}."),
            ),
            Problem::Requires {
                name,
                id,
                range,
                found: None,
            } => self.say(
                format!("{name} necesita {id} en una versión {range}, y no está."),
                format!("{name} needs {id} in a version {range}, and it is not there."),
            ),
            Problem::Incompatible { name, other } => self.say(
                format!("Según su autor, {name} no es compatible con {other}."),
                format!("According to its author, {name} is not compatible with {other}."),
            ),
            Problem::Cycle { names } => {
                let names = names.join(", ");
                self.say(
                    format!("Se necesitan entre sí y ninguno puede iniciarse primero: {names}."),
                    format!("They need each other and none can start first: {names}."),
                )
            }
            Problem::SamePlace { name, other } => self.say(
                format!("{name} y {other} tienen código distinto en el mismo sitio, así que no pueden usarse juntos."),
                format!("{name} and {other} have different code in the same place, so they cannot be used together."),
            ),
        }
    }

    pub fn would_install(self) -> String {
        self.say(
            "En la carpeta del juego se pondría:",
            "This would be put in the folder of the game:",
        )
    }

    pub fn rehearsed(self, folder: Option<&Path>) -> String {
        match folder {
            None => self.say(
                "Se ha instalado y quitado en una carpeta de pruebas sin dejar nada. El juego no se ha tocado.",
                "It was installed in a test folder and removed without leaving anything. The game was not touched.",
            ),
            Some(folder) => {
                let folder = folder.display();
                self.say(
                    format!("Se ha instalado, quitado y vuelto a instalar en {folder}. El juego no se ha tocado."),
                    format!("It was installed, removed and installed again in {folder}. The game was not touched."),
                )
            }
        }
    }

    pub fn built(self, built: &Built) -> String {
        let hash: String = built.sha256.iter().map(|b| format!("{b:02x}")).collect();
        let (path, size) = (built.path.display(), self.size(built.size));
        self.say(
            format!("Paquete creado: {path} ({size})\nSHA-256: {hash}"),
            format!("Package created: {path} ({size})\nSHA-256: {hash}"),
        )
    }

    pub fn installed(self, item: &Imported) -> String {
        let name = &item.name;
        let done = match item.arrival {
            ArrivalKind::Known => self.say(
                format!("{name} ya estaba en tu biblioteca."),
                format!("{name} was already in your library."),
            ),
            ArrivalKind::Update => self.say(
                format!("{name} se ha actualizado a esta versión."),
                format!("{name} was updated to this version."),
            ),
            ArrivalKind::New | ArrivalKind::SpareLoader => self.say(
                format!("{name} se ha añadido a tu biblioteca."),
                format!("{name} was added to your library."),
            ),
        };
        if !item.waits_for_consent {
            return done;
        }
        let consent = self.say(
            "Tiene código: ábrelo en «Mis mods» para revisarlo y aceptarlo.",
            "It has code: open it in \"My mods\" to review and accept it.",
        );
        format!("{done} {consent}")
    }

    pub fn installed_note(self) -> String {
        self.say(
            "Entrará en el juego cuando pulses «Jugar» en GummiHub. Si ya está abierto, pulsa «Volver a comprobar».",
            "It will go into the game when you press \"Play\" in GummiHub. If it is already open, press \"Check again\".",
        )
    }

    pub fn shelf(self, error: &ShelfError) -> String {
        match error {
            ShelfError::NoLibrary => self.say(
                "No se encuentra tu biblioteca de GummiHub. Abre GummiHub una vez y mira que no avise de ningún problema.",
                "Your GummiHub library was not found. Open GummiHub once and see that it reports no problem.",
            ),
            ShelfError::Settings(detail) => self.say(
                format!("No se pueden leer los ajustes de GummiHub: {detail}"),
                format!("The settings of GummiHub cannot be read: {detail}"),
            ),
            ShelfError::Library(error) => self.library(error),
        }
    }

    pub fn error(self, error: &ForgeError) -> String {
        match error {
            ForgeError::NotEmpty => self.say(
                "Esa carpeta ya tiene archivos. Elige una vacía o que no exista.",
                "That folder already has files. Choose one that is empty or does not exist.",
            ),
            ForgeError::HasErrors { .. } => self.has_errors(),
            ForgeError::BadDraft(errors) => {
                let lines: Vec<_> = errors
                    .iter()
                    .map(|error| {
                        let (problem, solution) = explain_manifest(error, self.0);
                        format!("{problem}\n  → {solution}")
                    })
                    .collect();
                lines.join("\n")
            }
            ForgeError::BadManifest(detail) => self.say(
                format!("«gummihub.json» no se puede leer, así que no se ha cambiado: {detail}"),
                format!("\"gummihub.json\" cannot be read, so it was not changed: {detail}"),
            ),
            ForgeError::InsideProject => self.say(
                "No se puede guardar nada dentro del proyecto, porque acabaría en el paquete. Elige otra carpeta.",
                "Nothing can be saved inside the project, because it would end up in the package. Choose another folder.",
            ),
            ForgeError::Exists => self.say(
                "Ya existe ese archivo. Usa otro nombre con -o, sube la versión con «describe --version», o sustitúyelo con --force.",
                "That file already exists. Use another name with -o, raise the version with \"describe --version\", or replace it with --force.",
            ),
            ForgeError::Package { path, error } => {
                format!("{}: {}", path.display(), self.library(error))
            }
            ForgeError::NotRestored(left) => {
                let left = left.join(", ");
                self.say(
                    format!("Al quitar el mod ha quedado algo en la carpeta de pruebas: {left}. Es un fallo de GummiForge: avisa a sus autores."),
                    format!("Something was left in the test folder after removing the mod: {left}. It is a bug of GummiForge: tell its authors."),
                )
            }
            ForgeError::Library(error) => self.library(error),
            ForgeError::Io { path, error } => format!("{}: {}", path.display(), self.io(error)),
            ForgeError::Deploy(_) => self.say(
                format!("No se ha podido completar: {error}"),
                format!("It could not be completed: {error}"),
            ),
        }
    }

    fn library(self, error: &LibraryError) -> String {
        let (spanish, english) = match error {
            LibraryError::Busy => (
                "GummiHub está usando la biblioteca. Inténtalo cuando termine.",
                "GummiHub is using the library. Try again when it finishes.",
            ),
            LibraryError::NoSpace { .. } => (
                "No hay espacio suficiente en el disco.",
                "There is not enough space on the disk.",
            ),
            LibraryError::Source(SourceError::OtherArchive) => (
                "está en RAR o 7z, y solo se abren ZIP. Extráelo y crea un ZIP.",
                "it is a RAR or 7z, and only ZIPs are opened. Extract it and create a ZIP.",
            ),
            LibraryError::Source(SourceError::Encrypted) => (
                "tiene contraseña. Extráelo y crea un ZIP sin ella.",
                "it has a password. Extract it and create a ZIP without one.",
            ),
            LibraryError::Source(SourceError::BadArchive(_) | SourceError::Compression) => (
                "no es un ZIP que se pueda leer, o está dañado. Vuelve a crearlo.",
                "it is not a ZIP that can be read, or it is damaged. Create it again.",
            ),
            LibraryError::Source(SourceError::Io(error)) => return self.io(error),
            LibraryError::Source(_) | LibraryError::Package(PackageError::TooMany) => (
                "tiene enlaces, nombres o rutas que no son seguros, o demasiados archivos. Quítalos.",
                "it has links, names or paths that are not safe, or too many files. Remove them.",
            ),
            LibraryError::Package(PackageError::Nothing) => (
                "dentro no hay ningún PAK ni mod de Lua o C++.",
                "there is no PAK and no Lua or C++ mod inside.",
            ),
            LibraryError::Package(PackageError::OldLoader | PackageError::Ambiguous) => (
                "trae su propio UE4SS de una forma que GummiHub no admite. Quítalo.",
                "it brings its own UE4SS in a way that GummiHub does not support. Remove it.",
            ),
            LibraryError::Pak(PakError::NewerVersion(_)) => (
                "es un PAK más nuevo de lo que el juego puede abrir. Créalo con Unreal 4.17.",
                "it is a newer PAK than the game can open. Create it with Unreal 4.17.",
            ),
            LibraryError::Pak(PakError::Encrypted) => (
                "es un PAK con el índice cifrado. Créalo sin cifrar.",
                "it is a PAK with an encrypted table of contents. Create it without encryption.",
            ),
            LibraryError::Pak(PakError::NotAPak | PakError::Damaged | PakError::Empty) => (
                "no es un PAK de Unreal, está vacío o está dañado. Vuelve a crearlo.",
                "it is not an Unreal PAK, it is empty or it is damaged. Create it again.",
            ),
            LibraryError::Blueprint => (
                "es un mod de tipo Blueprint, y GummiHub no los instala.",
                "it is a Blueprint mod, and GummiHub does not install them.",
            ),
            LibraryError::Manifest(error) => {
                let (problem, solution) = explain_manifest(error, self.0);
                return format!("{problem} {solution}");
            }
            error => {
                return self.say(
                    format!("No se ha podido completar: {error}"),
                    format!("It could not be completed: {error}"),
                );
            }
        };
        self.say(spanish, english)
    }

    /// Windows explains the rest, in its own language.
    fn io(self, error: &io::Error) -> String {
        match error.kind() {
            io::ErrorKind::NotFound => self.say("no existe.", "it does not exist."),
            io::ErrorKind::NotADirectory => self.say("no es una carpeta.", "it is not a folder."),
            io::ErrorKind::PermissionDenied => self.say(
                "no hay permiso, o lo usa otro programa.",
                "there is no permission, or another program is using it.",
            ),
            io::ErrorKind::StorageFull => self.say(
                "no hay espacio suficiente en el disco.",
                "there is not enough space on the disk.",
            ),
            _ => error.to_string(),
        }
    }

    /// With the units that Windows shows.
    pub fn size(self, bytes: u64) -> String {
        const UNITS: [&str; 4] = ["bytes", "KB", "MB", "GB"];
        let mut size = bytes as f64;
        let mut unit = 0;
        while size >= 1024.0 && unit + 1 < UNITS.len() {
            size /= 1024.0;
            unit += 1;
        }
        if unit == 0 {
            return format!("{bytes} bytes");
        }
        let text = format!("{size:.1} {}", UNITS[unit]);
        self.say(text.replace('.', ","), text)
    }
}
