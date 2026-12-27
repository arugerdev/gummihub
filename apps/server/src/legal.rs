//! What whoever uses the network accepts, and what is known about them.

use maud::{Html, html};

use crate::web::{Language, PROJECT};

pub fn rules(language: Language) -> Html {
    let t = |spanish, english| language.pick(spanish, english);
    let allowed: [(&str, &str); 4] = [
        (
            t(
                "Publica solo lo tuyo o lo que tengas permiso para compartir.",
                "Only publish what is yours or what you have permission to share.",
            ),
            t(
                "Citar al autor no es tener su permiso. No subas archivos del juego.",
                "Crediting the author is not having their permission. Do not upload files of the game.",
            ),
        ),
        (
            t("Nada dañino.", "Nothing harmful."),
            t(
                "Ni mods que roben datos, estropeen partidas o hagan algo que su ficha no dice.",
                "No mods that steal data, damage saves or do something that their sheet does not say.",
            ),
        ),
        (
            t("Respeta a las demás personas.", "Respect other people."),
            t(
                "Sin acoso, odio, amenazas, contenido sexual ni datos privados de nadie.",
                "No harassment, hate, threats, sexual content or anyone's private data.",
            ),
        ),
        (
            t("Sin engaños.", "No tricks."),
            t(
                "No te hagas pasar por nadie, no manipules valoraciones y no publiques anuncios.",
                "Do not pretend to be someone else, manipulate ratings or publish adverts.",
            ),
        ),
    ];
    html! {
        h1 { (t("Normas", "Rules")) }
        p { (t(
            "Valen para todo lo que se publica en la red de GummiHub. Al crear una cuenta las aceptas.",
            "They apply to everything published on the GummiHub network. By creating an account you accept them.",
        )) }
        ol { @for (title, body) in allowed { li { strong { (title) } " " (body) } } }
        h2 { (t("Revisión", "Review")) }
        p { (t(
            "Los mods, perfiles, capturas y desafíos se revisan antes de verse. Quien revisa puede rechazar o retirar algo, y siempre dice el motivo. Los comentarios se ven al momento y se moderan después. La revisión reduce el riesgo, pero no garantiza que un mod sea seguro o funcione. Usar mods es decisión tuya.",
            "Mods, profiles, captures and challenges are reviewed before they are seen. Whoever reviews can reject or withdraw something, and always says why. Comments are seen at once and moderated afterwards. The review lowers the risk, but does not guarantee that a mod is safe or works. Using mods is your decision.",
        )) }
        h2 { (t("Si algo no cumple las normas", "If something breaks the rules")) }
        ul {
            li { (t("Denúncialo desde su ficha, en GummiHub. Lo lee el equipo de revisión.", "Report it from its sheet, in GummiHub. The review team reads it.")) }
            li { (t(
                "Si es obra tuya y se publicó sin permiso, escribe al contacto del texto de privacidad. Di qué es, dónde está y por qué es tuyo. No hace falta cuenta en la red.",
                "If it is your work and was published without permission, write to the contact in the privacy text. Say what it is, where it is and why it is yours. No account on the network is needed.",
            )) }
            li { (t(
                "Una cuenta que incumple las normas puede quedar suspendida. Se puede pedir que lo mire otra vez una persona, en el mismo contacto.",
                "An account that breaks the rules can be suspended. You can ask for a person to look at it again, at the same contact.",
            )) }
        }
        h2 { (t("Lo que publicas", "What you publish")) }
        p { (t(
            "Sigue siendo tuyo. Permites que la red lo guarde y lo entregue a quien lo pida, hasta que lo retires. Quien ya lo descargó puede conservarlo.",
            "It is still yours. You allow the network to keep it and give it to whoever asks for it, until you withdraw it. Whoever has already downloaded it can keep it.",
        )) }
    }
}

pub fn privacy(language: Language, responsible: Option<&str>) -> Html {
    let t = |spanish, english| language.pick(spanish, english);
    let kept: [(&str, &str); 8] = [
        (
            t(
                "Cuenta, perfil, lo aprobado, comentarios y nube",
                "Account, profile, what was approved, comments and cloud",
            ),
            t("Hasta que lo borras", "Until you delete it"),
        ),
        (
            t("Lo rechazado o retirado", "What was rejected or withdrawn"),
            t(
                "90 días, y los archivos de mods, 7",
                "90 days, and the files of mods, 7",
            ),
        ),
        (
            t(
                "Sesiones y avisos sin usar",
                "Unused sessions and notifications",
            ),
            t("90 días", "90 days"),
        ),
        (
            t(
                "Número de tu cuenta de Steam, si juegas con amigos",
                "Number of your Steam account, if you play with friends",
            ),
            t(
                "90 días desde la última vez que juegas con GummiMulti",
                "90 days since the last time that you play with GummiMulti",
            ),
        ),
        (
            t(
                "Huella del nombre de una cuenta borrada, para que nadie lo ocupe",
                "Hash of the name of a deleted account, so that nobody takes it",
            ),
            t("90 días", "90 days"),
        ),
        (
            t(
                "Denuncias resueltas y registro de decisiones",
                "Settled reports and record of decisions",
            ),
            t("1 año", "1 year"),
        ),
        (
            t(
                "Huella de tu dirección de internet, para los límites",
                "Hash of your internet address, for the limits",
            ),
            t("1 o 2 días", "1 or 2 days"),
        ),
        (t("Copias de seguridad", "Backups"), t("30 días", "30 days")),
    ];
    html! {
        h1 { (t("Privacidad", "Privacy")) }
        h2 { (t("Quién responde", "Who is responsible")) }
        p { (responsible.unwrap_or("arugerdev")) (t(", que mantiene GummiHub.", ", who maintains GummiHub.")) }
        p {
            (t("Para escribir en privado: ", "To write in private: "))
            a href={ (PROJECT) "/security/advisories/new" } { (t("formulario de GitHub", "GitHub form")) } ". "
            (t(
                "Es el de los avisos de seguridad y sirve también para privacidad y autoría. Hace falta una cuenta de GitHub. No escribas datos personales en las incidencias, que son públicas.",
                "It is the one for security reports, and is also for privacy and authorship. A GitHub account is needed. Do not write personal data in the issues, which are public.",
            ))
        }
        h2 { (t("Sin cuenta", "Without an account")) }
        p { (t(
            "Puedes ver la web e instalar mods. El servidor recibe tu dirección de internet, como cualquier web, y la usa para limitar abusos. Al instalar un mod recibe esa petición, pero no se guarda quién lo pidió. Para avisarte de mods dañinos o de versiones nuevas, GummiHub pide las listas enteras y compara en tu equipo. No hay publicidad, seguimiento ni cookies.",
            "You can see the website and install mods. The server receives your internet address, like any website, and uses it to limit abuse. When you install a mod it receives that request, but who asked for it is not kept. To warn you about harmful mods or new versions, GummiHub asks for the whole lists and compares them on your computer. There are no adverts, tracking or cookies.",
        )) }
        h2 { (t("Con cuenta", "With an account")) }
        p { (t(
            "Se guarda tu usuario, la contraseña transformada para que no se pueda leer, lo que escribes y publicas, y lo que haces con otras personas, como seguirlas o bloquearlas. Si activas la nube, también tus perfiles y ajustes. Si juegas con el mod GummiMulti, también el número de tu cuenta de Steam, que solo reciben tus amigos de la red para poder invitarte. No se pide correo ni nombre real. Tu perfil es privado hasta que lo haces público. Los avisos de una denuncia los lee el equipo de revisión.",
            "It keeps your username, the password transformed so that it cannot be read, what you write and publish, and what you do with other people, such as following or blocking them. If you turn on the cloud, also your profiles and settings. If you play with the GummiMulti mod, also the number of your Steam account, which only your friends on the network receive so that they can invite you. No email or real name is asked for. Your profile is private until you make it public. Reports are read by the review team.",
        )) }
        p { (t(
            "Se usa para darte el servicio que pides al crear la cuenta, que es el acuerdo entre tú y la red. Los límites, las denuncias y la moderación se basan en el interés legítimo de mantenerla segura. No se vende ni se cede.",
            "It is used to give you the service that you ask for when creating the account, which is the agreement between you and the network. The limits, reports and moderation are based on the legitimate interest of keeping it safe. It is not sold or given away.",
        )) }
        h2 { (t("Cuánto se guarda", "How long it is kept")) }
        dl { @for (what, long) in kept { dt { (what) } dd { (long) } } }
        h2 { (t("Dónde está", "Where it is")) }
        p { (t(
            "En Vercel y Neon, que alojan el servidor y los datos en Fráncfort (Alemania). Son empresas de Estados Unidos y pueden tratar datos allí con las garantías de sus contratos. Pueden guardar un registro técnico de las conexiones durante un tiempo.",
            "With Vercel and Neon, which host the server and the data in Frankfurt (Germany). They are companies from the United States and may process data there with the guarantees in their contracts. They may keep a technical record of the connections for some time.",
        )) }
        h2 { (t("Lo que puedes hacer", "What you can do")) }
        ul {
            li { (t("Descargar todo lo tuyo: en GummiHub, Comunidad, Mi cuenta, «Exportar mis datos».", "Download everything of yours: in GummiHub, Community, My account, \"Export my data\".")) }
            li { (t("Borrar la cuenta en el mismo sitio. Se borra al momento, y de las copias en 30 días. El registro de decisiones puede nombrarla hasta que caduca.", "Delete the account in the same place. It is deleted at once, and from the backups in 30 days. The record of decisions can name it until it expires.")) }
            li { (t("Corregir, oponerte o preguntar, en el contacto de arriba.", "Correct, object or ask, at the contact above.")) }
            li { (t("Reclamar ante la autoridad de protección de datos de tu país. En España, la AEPD.", "Complain to the data protection authority of your country. In Spain, the AEPD.")) }
        }
        p { (t("Para tener cuenta hay que haber cumplido 14 años.", "You have to be at least 14 years old to have an account.")) }
    }
}
