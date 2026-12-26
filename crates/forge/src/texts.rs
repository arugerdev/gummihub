//! How each finding is explained and what solves it, in both languages. The command line and
//! the interface show the same.

use gummi_core::Language;
use gummi_library::{ManifestError, ManifestField};

use crate::{Finding, Severity};

/// Spanish and English.
type Text = [&'static str; 2];

pub(crate) fn pick(language: Language, text: Text) -> &'static str {
    match language {
        Language::Spanish => text[0],
        Language::English => text[1],
    }
}

impl Severity {
    pub fn label(self, language: Language) -> &'static str {
        pick(
            language,
            match self {
                Self::Error => ["Error", "Error"],
                Self::Warning => ["Aviso", "Warning"],
                Self::Note => ["Nota", "Note"],
            },
        )
    }
}

impl Finding {
    /// What happens and how to solve it.
    pub fn explain(&self, language: Language) -> (String, &'static str) {
        if let Self::Manifest(error) = self {
            return explain_manifest(error, language);
        }
        let (problem, solution) = self.text();
        let mut problem = pick(language, problem).to_owned();
        if let Self::NewerPak(version) = self {
            problem = problem.replace("{}", &version.to_string());
        }
        (problem, pick(language, solution))
    }

    fn text(&self) -> (Text, Text) {
        match self {
            // Explained apart, because it says which field.
            Self::Manifest(_) | Self::NoManifest => (
                [
                    "Falta la descripción del mod.",
                    "The description of the mod is missing.",
                ],
                [
                    "Rellena el identificador, el nombre y la versión. GummiForge crea el archivo «gummihub.json».",
                    "Fill in the id, the name and the version. GummiForge creates the \"gummihub.json\" file.",
                ],
            ),
            Self::UnsafeName => (
                [
                    "Windows no admite este nombre de archivo o carpeta.",
                    "Windows does not support this name for a file or folder.",
                ],
                [
                    "Cámbialo: no puede acabar en punto o espacio, ni llamarse como un dispositivo (con, nul, com1…).",
                    "Rename it: it cannot end in a dot or a space, nor be called like a device (con, nul, com1…).",
                ],
            ),
            Self::SameName => (
                [
                    "Hay otro con el mismo nombre, salvo por las mayúsculas.",
                    "There is another one with the same name, except for the capital letters.",
                ],
                [
                    "Para Windows y para el juego son el mismo archivo. Borra uno o cámbiale el nombre.",
                    "To Windows and to the game they are the same file. Delete one or rename it.",
                ],
            ),
            Self::Link => (
                [
                    "Es un enlace, no un archivo o carpeta de verdad.",
                    "It is a link, not a real file or folder.",
                ],
                [
                    "Sustitúyelo por una copia de lo que enlaza.",
                    "Replace it with a copy of what it links to.",
                ],
            ),
            Self::TooMany => (
                [
                    "Hay demasiados archivos (más de 20 000) o demasiadas carpetas unas dentro de otras.",
                    "There are too many files (over 20,000) or too many nested folders.",
                ],
                [
                    "Deja solo los archivos que tu mod cambia.",
                    "Leave only the files that your mod changes.",
                ],
            ),
            Self::Nothing => (
                [
                    "El proyecto todavía no tiene nada que instalar.",
                    "The project has nothing to install yet.",
                ],
                [
                    "Pon los archivos del juego en «pak», el código para UE4SS en «code», o un PAK ya hecho junto a «gummihub.json».",
                    "Put the files of the game in \"pak\", the code for UE4SS in \"code\", or a finished PAK next to \"gummihub.json\".",
                ],
            ),
            Self::NoEntryPoint => (
                [
                    "UE4SS no iniciaría el código, porque no está donde lo busca.",
                    "UE4SS would not start the code, because it is not where it looks for it.",
                ],
                [
                    "Un mod de Lua empieza en «code/Scripts/main.lua» y uno de C++ en «code/dlls/main.dll».",
                    "A Lua mod starts at \"code/Scripts/main.lua\" and a C++ one at \"code/dlls/main.dll\".",
                ],
            ),
            Self::HasLoader => (
                [
                    "Dentro de «code» está el propio UE4SS o parte de él.",
                    "UE4SS itself, or a part of it, is inside \"code\".",
                ],
                [
                    "Quítalo y deja solo tu mod. Cada jugador instala su UE4SS.",
                    "Remove it and leave only your mod. Each player installs their own UE4SS.",
                ],
            ),
            Self::OutsideGame => (
                [
                    "No está en una carpeta que el juego vaya a leer.",
                    "It is not in a folder that the game would read.",
                ],
                [
                    "Dentro de «pak» la ruta empieza por «KINGDOM HEARTS III/Content». Si viene de Unreal, cambia el nombre de «TresGame» por «KINGDOM HEARTS III». Si viene de un extractor, «Game» es «KINGDOM HEARTS III/Content».",
                    "Inside \"pak\" the path starts with \"KINGDOM HEARTS III/Content\". If it comes from Unreal, rename \"TresGame\" to \"KINGDOM HEARTS III\". If it comes from an extractor, \"Game\" is \"KINGDOM HEARTS III/Content\".",
                ],
            ),
            Self::Blueprint => (
                [
                    "Es un mod de tipo Blueprint, que necesita una función de UE4SS que nadie ha comprobado en este juego.",
                    "It is a Blueprint mod, which needs a feature of UE4SS that nobody has checked with this game.",
                ],
                [
                    "GummiHub no los instala. Hazlo sustituyendo archivos del juego o con Lua.",
                    "GummiHub does not install them. Make it by replacing files of the game or with Lua.",
                ],
            ),
            Self::NotAnAsset => (
                [
                    "No es un archivo de Unreal, aunque tenga su extensión, o está cortado.",
                    "It is not an Unreal file, even though it has its extension, or it is cut off.",
                ],
                [
                    "Vuelve a copiarlo desde la carpeta «Saved/Cooked» de tu proyecto de Unreal.",
                    "Copy it again from the \"Saved/Cooked\" folder of your Unreal project.",
                ],
            ),
            Self::NotCooked => (
                [
                    "Es un archivo del editor de Unreal, sin preparar para el juego, que no lo abriría.",
                    "It is a file of the Unreal editor, not prepared for the game, which would not open it.",
                ],
                [
                    "En Unreal usa «Cook Content for Windows» y copia el resultado de «Saved/Cooked», no el de «Content».",
                    "In Unreal use \"Cook Content for Windows\" and copy the result from \"Saved/Cooked\", not from \"Content\".",
                ],
            ),
            Self::NewerAsset => (
                [
                    "Parece hecho con una versión de Unreal más nueva que la del juego.",
                    "It seems to be made with a newer version of Unreal than the game's.",
                ],
                [
                    "Prepáralo con Unreal 4.17 o con el motor adaptado que usa la comunidad de KH3.",
                    "Prepare it with Unreal 4.17 or with the adapted engine that the KH3 community uses.",
                ],
            ),
            Self::NoHeader => (
                [
                    "Falta el «.uasset» o «.umap» al que pertenece.",
                    "The \".uasset\" or \".umap\" it belongs to is missing.",
                ],
                [
                    "Copia a su lado el que tiene el mismo nombre.",
                    "Copy the one with the same name next to it.",
                ],
            ),
            Self::NoBody => (
                [
                    "Falta su «.uexp», donde están los datos.",
                    "Its \".uexp\", where the data is, is missing.",
                ],
                [
                    "Copia a su lado el que tiene el mismo nombre.",
                    "Copy the one with the same name next to it.",
                ],
            ),
            Self::CutBody => (
                [
                    "Parece cortado: le falta la marca con la que terminan estos archivos.",
                    "It seems cut off: it lacks the mark that ends these files.",
                ],
                [
                    "Vuelve a copiarlo. Si lo editaste a mano, tiene que acabar en C1 83 2A 9E.",
                    "Copy it again. If you edited it by hand, it has to end in C1 83 2A 9E.",
                ],
            ),
            Self::SamePakName => (
                [
                    "Ya hay un PAK con el nombre del que se va a crear.",
                    "There is already a PAK with the name of the one to be created.",
                ],
                [
                    "Si es uno que hiciste antes con los mismos archivos, bórralo. Si no, cámbiale el nombre.",
                    "If you made it earlier with the same files, delete it. Otherwise rename it.",
                ],
            ),
            Self::BrokenPak => (
                [
                    "No es un PAK de Unreal, está vacío o está dañado.",
                    "It is not an Unreal PAK, it is empty or it is damaged.",
                ],
                [
                    "Vuelve a crearlo, o pon sus archivos en «pak» y GummiForge lo hará.",
                    "Create it again, or put its files in \"pak\" and GummiForge will do it.",
                ],
            ),
            Self::NewerPak(_) => (
                [
                    "Es un PAK de la versión {}, y el juego solo puede abrir hasta la 4.",
                    "It is a version {} PAK, and the game can only open up to 4.",
                ],
                [
                    "Créalo con el UnrealPak de Unreal 4.17, o pon sus archivos en «pak» y GummiForge lo hará.",
                    "Create it with the UnrealPak of Unreal 4.17, or put its files in \"pak\" and GummiForge will do it.",
                ],
            ),
            Self::EncryptedPak => (
                [
                    "Su índice está cifrado, así que no se puede saber qué cambia.",
                    "Its table of contents is encrypted, so there is no way to know what it changes.",
                ],
                ["Créalo sin cifrar.", "Create it without encryption."],
            ),
            Self::OtherGame => (
                [
                    "No contiene nada en la carpeta de Kingdom Hearts III.",
                    "It has nothing in the folder of Kingdom Hearts III.",
                ],
                [
                    "Comprueba que las rutas de dentro empiezan por «KINGDOM HEARTS III/Content».",
                    "Check that the paths inside start with \"KINGDOM HEARTS III/Content\".",
                ],
            ),
            Self::NotALibrary => (
                [
                    "No es una DLL de Windows de 64 bits, que es la que necesita el juego.",
                    "It is not a 64-bit Windows DLL, which is what the game needs.",
                ],
                ["Compílala para x64.", "Compile it for x64."],
            ),
            Self::NoExports => (
                [
                    "A la DLL le faltan funciones que UE4SS busca para iniciarla.",
                    "The DLL lacks functions that UE4SS looks for to start it.",
                ],
                [
                    "Tiene que exportar «start_mod» y «uninstall_mod» con extern \"C\".",
                    "It has to export \"start_mod\" and \"uninstall_mod\" with extern \"C\".",
                ],
            ),
            Self::ScriptEncoding => (
                [
                    "Empieza con una marca de codificación (BOM), y UE4SS 4 no puede leerlo.",
                    "It starts with an encoding mark (BOM), and UE4SS 4 cannot read it.",
                ],
                [
                    "Guárdalo como UTF-8 sin BOM.",
                    "Save it as UTF-8 without BOM.",
                ],
            ),
            Self::NoDocuments => (
                [
                    "No hay ningún texto que diga qué hace el mod, quién lo hizo y si se puede reutilizar.",
                    "There is no text that says what the mod does, who made it and whether it can be reused.",
                ],
                [
                    "Añade un «LEEME.txt» y, si quieres, una «LICENCIA.txt».",
                    "Add a \"README.txt\" and, if you want, a \"LICENSE.txt\".",
                ],
            ),
            Self::NeedsLoader => (
                [
                    "El mod ejecuta código, así que necesita UE4SS.",
                    "The mod runs code, so it needs UE4SS.",
                ],
                [
                    "Dilo donde lo publiques. Quien lo instale tendrá que aceptar que ejecuta código.",
                    "Say so where you publish it. Whoever installs it has to accept that it runs code.",
                ],
            ),
            Self::ForcedStart => (
                [
                    "No irá en el paquete: haría que el mod se iniciara aunque el jugador lo desactive.",
                    "It will not be in the package: it would start the mod even if the player turns it off.",
                ],
                [
                    "No hace falta. GummiHub ya activa el mod en UE4SS.",
                    "It is not needed. GummiHub already turns the mod on in UE4SS.",
                ],
            ),
            Self::LeftOut => (
                [
                    "No irá en el paquete, porque no está en «pak» ni en «code» o es un archivo oculto.",
                    "It will not be in the package, because it is not in \"pak\" or \"code\" or it is a hidden file.",
                ],
                [
                    "Si forma parte del mod, muévelo a una de esas carpetas.",
                    "If it is part of the mod, move it to one of those folders.",
                ],
            ),
        }
    }
}

/// What is wrong in the description and how to solve it.
pub fn explain_manifest(error: &ManifestError, language: Language) -> (String, &'static str) {
    let (problem, solution): (Text, Text) = match error {
        ManifestError::NewerSchema(_) => (
            [
                "«gummihub.json» se hizo para una versión más nueva de GummiHub.",
                "\"gummihub.json\" was made for a newer version of GummiHub.",
            ],
            ["Actualiza GummiHub.", "Update GummiHub."],
        ),
        ManifestError::Invalid(detail) => {
            let problem = pick(
                language,
                [
                    "«gummihub.json» no se puede leer",
                    "\"gummihub.json\" cannot be read",
                ],
            );
            let solution = pick(
                language,
                [
                    "Corrige esa línea, o borra el archivo y rellena la descripción otra vez.",
                    "Correct that line, or delete the file and fill in the description again.",
                ],
            );
            return (format!("{problem}: {detail}."), solution);
        }
        ManifestError::Field { field, .. } => match field {
            ManifestField::Schema => (
                [
                    "Falta «schema» o no es válido.",
                    "\"schema\" is missing or not valid.",
                ],
                ["Tiene que ser 1.", "It has to be 1."],
            ),
            ManifestField::Id => (
                [
                    "El identificador falta o no es válido.",
                    "The id is missing or not valid.",
                ],
                [
                    "Usa de 3 a 64 letras minúsculas sin acentos, números, puntos o guiones, por ejemplo «autora.espada-dorada». Empieza por letra o número y no acaba en punto. Antes del primer punto no puede ir un nombre reservado de Windows (con, aux, nul…). No lo cambies después de publicar.",
                    "Use 3 to 64 plain lowercase letters, numbers, dots or hyphens, such as \"author.golden-sword\". It starts with a letter or number and does not end in a dot. Before the first dot there cannot be a name that Windows reserves (con, aux, nul…). Do not change it after publishing.",
                ],
            ),
            ManifestField::Name => (
                [
                    "El nombre falta o no es válido.",
                    "The name is missing or not valid.",
                ],
                [
                    "Escribe un nombre de hasta 60 caracteres.",
                    "Write a name of up to 60 characters.",
                ],
            ),
            ManifestField::Version => (
                [
                    "La versión falta o no es válida.",
                    "The version is missing or not valid.",
                ],
                [
                    "Son tres números separados por puntos, como 1.0.0. Súbela cada vez que publiques.",
                    "It is three numbers separated by dots, such as 1.0.0. Raise it each time you publish.",
                ],
            ),
            ManifestField::Requires => (
                [
                    "La lista de mods que necesita no es válida.",
                    "The list of mods it needs is not valid.",
                ],
                [
                    "Cada uno aparece una sola vez, con su identificador y sus versiones, por ejemplo «^2.0» o «>=1.2, <3». No puede ser el propio mod, y entre las dos listas caben 100.",
                    "Each one appears only once, with its id and its versions, such as \"^2.0\" or \">=1.2, <3\". It cannot be the mod itself, and both lists together hold 100.",
                ],
            ),
            ManifestField::Incompatible => (
                [
                    "La lista de mods incompatibles no es válida.",
                    "The list of incompatible mods is not valid.",
                ],
                [
                    "Pon el identificador de cada uno. No puede ser el propio mod ni uno que necesita.",
                    "Write the id of each one. It cannot be the mod itself nor one it needs.",
                ],
            ),
        },
    };
    (pick(language, problem).to_owned(), pick(language, solution))
}
