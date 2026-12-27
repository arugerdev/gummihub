//! The website: what GummiHub is, how to get it, and the sheets of the mods. It only shows what
//! anyone without an account can see, and has no scripts.

use std::sync::Arc;

use axum::Router;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use gummi_community::{
    Browse, Call, Item, Kind, Order, Page, Permission, Publication, Refusal, Reply, Sheet,
    State as Stage, read_code,
};
use maud::{DOCTYPE, Html, html};
use serde::Deserialize;

use crate::community::Trouble;
use crate::http::{Server, Shared};
use crate::legal;

pub const PROJECT: &str = "https://github.com/arugerdev/gummihub";
/// Where the store of the pictures is depends on who runs the server.
const POLICY: &str = "default-src 'none'; style-src 'self'; img-src 'self' https:; \
    form-action 'self'; base-uri 'none'; frame-ancestors 'none'";
/// A withdrawn mod cannot be seen for longer than this.
const PAGE_KEPT: &str = "public, max-age=0, s-maxage=60";
const FILE_KEPT: &str = "public, max-age=3600";
const LATEST: usize = 6;
const MAX_WORDS: usize = 100;

const STYLE: &str = include_str!("web.css");
const MARK: &[u8] = include_bytes!("../../../assets/brand/mark-small.svg");

macro_rules! pictures {
    ($($name:literal),*) => {
        /// Those of the repository that the pages use.
        const PICTURES: &[(&str, &[u8])] = &[$((
            $name,
            include_bytes!(concat!("../../../assets/", $name)),
        )),*];
    };
}

pictures!(
    "brand/logo-dark.svg",
    "brand/logo-light.svg",
    "screenshots/profile-en.webp",
    "screenshots/profile-es.webp",
    "screenshots/profiles-en.webp",
    "screenshots/profiles-es.webp"
);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Spanish,
    English,
}

impl Language {
    const ALL: [Self; 2] = [Self::Spanish, Self::English];

    fn name(self) -> &'static str {
        self.pick("es", "en")
    }

    pub fn pick<T>(self, spanish: T, english: T) -> T {
        match self {
            Self::Spanish => spanish,
            Self::English => english,
        }
    }

    fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|known| known.name() == name)
    }

    /// The first one that the browser asks for and there is.
    fn of(headers: &HeaderMap) -> Self {
        let asked = headers.get(header::ACCEPT_LANGUAGE);
        let asked = asked.and_then(|asked| asked.to_str().ok()).unwrap_or("");
        let mut asked = asked.split(',').filter_map(|part| part.trim().get(..2));
        asked
            .find_map(|name| Self::named(&name.to_ascii_lowercase()))
            .unwrap_or(Self::English)
    }
}

pub fn routes() -> Router<Arc<Server>> {
    Router::new()
        .route("/", get(choose))
        .route("/mods/{code}", get(choose_sheet))
        .route("/{language}", get(home))
        .route("/{language}/rules", get(rules))
        .route("/{language}/privacy", get(privacy))
        .route("/{language}/mods", get(mods))
        .route("/{language}/mods/{code}", get(sheet))
        .route(
            "/site.css",
            get(async || file("text/css; charset=utf-8", STYLE)),
        )
        .route("/favicon.svg", get(async || file("image/svg+xml", MARK)))
        .route("/pictures/{folder}/{name}", get(picture))
        .fallback(lost)
}

fn file(kind: &'static str, content: impl IntoResponse) -> Response {
    let headers = [
        (header::CONTENT_TYPE, kind),
        (header::CACHE_CONTROL, FILE_KEPT),
    ];
    (headers, content).into_response()
}

async fn picture(headers: HeaderMap, Path((folder, name)): Path<(String, String)>) -> Response {
    let wanted = format!("{folder}/{name}");
    match PICTURES.iter().find(|(known, _)| *known == wanted) {
        Some((_, content)) if name.ends_with(".svg") => file("image/svg+xml", *content),
        Some((_, content)) => file("image/webp", *content),
        None => missing(Language::of(&headers)),
    }
}

async fn choose(headers: HeaderMap) -> Redirect {
    Redirect::temporary(&format!("/{}", Language::of(&headers).name()))
}

/// The address that people share does not say in which language it is read.
async fn choose_sheet(headers: HeaderMap, Path(code): Path<String>) -> Response {
    let language = Language::of(&headers);
    match read_code(&code) {
        Some(code) => {
            Redirect::temporary(&format!("/{}/mods/{code}", language.name())).into_response()
        }
        None => missing(language),
    }
}

async fn lost(headers: HeaderMap) -> Response {
    missing(Language::of(&headers))
}

fn page(status: StatusCode, kept: &'static str, content: Html) -> Response {
    let headers = [
        (header::CACHE_CONTROL, kept),
        (header::CONTENT_SECURITY_POLICY, POLICY),
        (header::REFERRER_POLICY, "no-referrer"),
    ];
    let content = axum::response::Html(content.into_string());
    (status, headers, content).into_response()
}

fn problem(language: Language, status: StatusCode, title: &str, body: &str) -> Response {
    let content = html! {
        h1 { (title) }
        p { (body) }
        p { a.button href={ "/" (language.name()) "/mods" } { (language.pick("Ver los mods", "See the mods")) } }
    };
    let content = whole(language, "/mods", title, body, false, content);
    page(status, "no-store", content)
}

fn missing(language: Language) -> Response {
    problem(
        language,
        StatusCode::NOT_FOUND,
        language.pick("Aquí no hay nada", "There is nothing here"),
        language.pick(
            "Puede que se haya retirado o que la dirección no esté bien escrita.",
            "It may have been withdrawn, or the address may be wrong.",
        ),
    )
}

/// The same as anyone without an account would be answered.
async fn asked<T: Send + 'static>(
    language: Language,
    server: Arc<Server>,
    call: Call,
    read: impl FnOnce(Reply) -> Option<T> + Send + 'static,
) -> Result<T, Response> {
    let answer = tokio::task::spawn_blocking(move || server.community.call(None, call)).await;
    let trouble = match answer {
        Ok(Ok(reply)) => return read(reply).ok_or_else(|| missing(language)),
        Ok(Err(Trouble::Refused(Refusal::NotFound))) => return Err(missing(language)),
        Ok(Err(trouble)) => trouble.to_string(),
        Err(error) => error.to_string(),
    };
    eprintln!("{trouble}");
    Err(problem(
        language,
        StatusCode::SERVICE_UNAVAILABLE,
        language.pick("La red no responde", "The network does not answer"),
        language.pick(
            "Prueba otra vez en unos minutos.",
            "Try again in a few minutes.",
        ),
    ))
}

async fn browse(language: Language, server: Arc<Server>, wanted: Browse) -> Result<Page, Response> {
    let call = Call::Browse(wanted);
    asked(language, server, call, |reply| match reply {
        Reply::Page(page) => Some(page),
        _ => None,
    })
    .await
}

async fn home(State(server): Shared, headers: HeaderMap, Path(name): Path<String>) -> Response {
    let Some(language) = Language::named(&name) else {
        return missing(Language::of(&headers));
    };
    let wanted = Browse {
        kind: Kind::Mod,
        ..Browse::default()
    };
    // What GummiHub is can be read even if the database does not answer.
    let latest = browse(language, Arc::clone(&server), wanted).await;
    let kept = if latest.is_ok() {
        PAGE_KEPT
    } else {
        "no-store"
    };
    let latest = latest.map_or_else(|_| Vec::new(), |page| page.items);
    let t = |spanish, english| language.pick(spanish, english);
    let shot = |name: &str, says: &str| {
        html! {
            img src={ "/pictures/screenshots/" (name) "-" (language.name()) ".webp" } alt=(says)
                width="1280" height="800" loading="lazy";
        }
    };
    let points = [
        (
            t("Mods revisados", "Reviewed mods"),
            t(
                "Cada archivo se analiza y se prueba antes de publicarse. Se instala con un clic, con lo que necesite.",
                "Each file is scanned and tried before it is published. It is installed with one click, with what it needs.",
            ),
        ),
        (
            t("Perfiles", "Profiles"),
            t(
                "Guarda varias combinaciones de mods y cambia entre ellas. Comparte una con un código.",
                "Keep several combinations of mods and switch between them. Share one with a code.",
            ),
        ),
        (
            t("El juego, como estaba", "The game, as it was"),
            t(
                "Anota cada archivo que pone en el juego y lo quita después. Copia tus partidas antes de jugar con mods.",
                "It notes every file that it puts in the game and removes it afterwards. It copies your saves before playing with mods.",
            ),
        ),
    ];
    let content = html! {
        section.hero {
            h1 { (t("Tus mods de Kingdom Hearts, en un solo sitio", "Your Kingdom Hearts mods, in one place")) }
            p.lead {
                (t(
                    "GummiHub es un programa gratuito y de código abierto para Windows. Instala mods, los combina en perfiles e inicia Kingdom Hearts III por Steam.",
                    "GummiHub is a free, open-source program for Windows. It installs mods, combines them in profiles and starts Kingdom Hearts III through Steam.",
                ))
            }
            (download(language, server.app.as_deref()))
        }
        figure { (shot("profiles", t("Mis perfiles, con el botón Jugar en cada uno", "My profiles, with a Play button on each"))) }
        ul.points {
            @for (title, body) in points {
                li { h2 { (title) } p { (body) } }
            }
        }
        @if !latest.is_empty() {
            section {
                h2 { (t("Últimos mods", "Latest mods")) }
                (cards(language, &latest[..latest.len().min(LATEST)]))
                p { a.button href={ "/" (language.name()) "/mods" } { (t("Ver todos", "See them all")) } }
            }
        }
        figure {
            (shot("profile", t("Un perfil con sus mods, versiones y prioridad", "A profile with its mods, versions and priority")))
            figcaption { (t("Capturas con un juego simulado y mods inventados.", "Screenshots with a simulated game and made-up mods.")) }
        }
    };
    let title = t(
        "GummiHub, mods para Kingdom Hearts III",
        "GummiHub, mods for Kingdom Hearts III",
    );
    let says = t(
        "Instala mods de Kingdom Hearts III, combínalos en perfiles y juega por Steam.",
        "Install Kingdom Hearts III mods, combine them in profiles and play through Steam.",
    );
    page(
        StatusCode::OK,
        kept,
        whole(language, "", title, says, true, content),
    )
}

fn download(language: Language, version: Option<&str>) -> Html {
    let t = |spanish, english| language.pick(spanish, english);
    html! {
        div.download #download {
            @if let Some(version) = version {
                p {
                    a.button.main href={
                        (PROJECT) "/releases/download/v" (version) "/GummiHub_" (version) "_x64-setup.exe"
                    } { (t("Descargar para Windows", "Download for Windows")) }
                }
                p.aside {
                    (t("Versión", "Version")) " " (version) ". Windows 10 " (t("u", "or")) " 11. "
                    a href={ (PROJECT) "/releases/tag/v" (version) } { (t("Qué trae", "What is in it")) }
                }
            } @else {
                p { strong { (t("Todavía no se puede descargar.", "It cannot be downloaded yet.")) } " "
                    (t("Estamos preparando la primera versión.", "The first version is on its way.")) }
                p { a.button href=(PROJECT) { (t("Seguir el proyecto en GitHub", "Follow the project on GitHub")) } }
            }
        }
    }
}

async fn rules(headers: HeaderMap, Path(name): Path<String>) -> Response {
    let Some(language) = Language::named(&name) else {
        return missing(Language::of(&headers));
    };
    let title = language.pick("Normas", "Rules");
    let content = html! { article { (legal::rules(language)) } };
    let says = language.pick(
        "Normas de la red de GummiHub.",
        "Rules of the GummiHub network.",
    );
    let content = whole(language, "/rules", title, says, true, content);
    page(StatusCode::OK, PAGE_KEPT, content)
}

async fn privacy(State(server): Shared, headers: HeaderMap, Path(name): Path<String>) -> Response {
    let Some(language) = Language::named(&name) else {
        return missing(Language::of(&headers));
    };
    let title = language.pick("Privacidad", "Privacy");
    let content = html! { article { (legal::privacy(language, server.responsible.as_deref())) } };
    let says = language.pick(
        "Qué sabe de ti la red de GummiHub.",
        "What the GummiHub network knows about you.",
    );
    let content = whole(language, "/privacy", title, says, true, content);
    page(StatusCode::OK, PAGE_KEPT, content)
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Wanted {
    q: String,
    order: Order,
    page: u32,
}

async fn mods(
    State(server): Shared,
    headers: HeaderMap,
    Path(name): Path<String>,
    wanted: Result<Query<Wanted>, QueryRejection>,
) -> Response {
    let (Some(language), Ok(Query(wanted))) = (Language::named(&name), wanted) else {
        return missing(Language::of(&headers));
    };
    let t = |spanish, english| language.pick(spanish, english);
    let words: String = wanted.q.trim().chars().take(MAX_WORDS).collect();
    let order = if wanted.order == Order::Rated {
        "rated"
    } else {
        "recent"
    };
    let found = browse(
        language,
        server,
        Browse {
            kind: Kind::Mod,
            words: words.clone(),
            order: wanted.order,
            page: wanted.page,
            ..Browse::default()
        },
    );
    let found = match found.await {
        Ok(found) => found,
        Err(response) => return response,
    };
    let other = |number: u32| {
        let mut query = url::form_urlencoded::Serializer::new(String::new());
        query.append_pair("q", &words).append_pair("order", order);
        query.append_pair("page", &number.to_string());
        format!("/{}/mods?{}", language.name(), query.finish())
    };
    let title = "Mods";
    let content = html! {
        h1 { (title) }
        p { (t(
            "Los mods de la red de GummiHub. Se instalan desde el programa, en Explorar.",
            "The mods of the GummiHub network. They are installed from the program, in Explore.",
        )) }
        form.search action={ "/" (language.name()) "/mods" } {
            label.grow { span { (t("Buscar", "Search")) }
                input type="search" name="q" maxlength=(MAX_WORDS) value=(words)
                    placeholder=(t("Título o autor", "Title or author")); }
            label { span { (t("Ordenar por", "Sort by")) }
                select name="order" {
                    option value="recent" selected[order == "recent"] { (t("Más recientes", "Newest")) }
                    option value="rated" selected[order == "rated"] { (t("Mejor valorados", "Best rated")) }
                }
            }
            button { (t("Buscar", "Search")) }
        }
        @if found.items.is_empty() {
            p { @if words.is_empty() && wanted.page == 0 {
                (t("Todavía no hay mods publicados.", "No mods have been published yet."))
            } @else { (t("No hay nada que coincida.", "Nothing matches.")) } }
        } @else { (cards(language, &found.items)) }
        nav.pages aria-label=(t("Páginas", "Pages")) {
            @if let Some(before) = wanted.page.checked_sub(1) {
                a.button rel="prev" href=(other(before)) { (t("Anteriores", "Previous")) }
            }
            @if found.more {
                a.button rel="next" href=(other(wanted.page.saturating_add(1))) { (t("Siguientes", "Next")) }
            }
        }
    };
    let says = t(
        "Mods revisados para Kingdom Hearts III.",
        "Reviewed mods for Kingdom Hearts III.",
    );
    // A search is not a page to be found by other searches.
    let listed = words.is_empty();
    page(
        StatusCode::OK,
        PAGE_KEPT,
        whole(language, "/mods", title, says, listed, content),
    )
}

fn cards(language: Language, items: &[Item]) -> Html {
    html! {
        ul.cards {
            @for item in items {
                li {
                    @match item.image {
                        Some(image) => img src={ "/v1/images/" (image) } alt="" loading="lazy";,
                        None => div.blank aria-hidden="true" {}
                    }
                    h3 { a href={ "/" (language.name()) "/mods/" (item.code) } { (item.title) } }
                    p.aside {
                        (language.pick("De", "By")) " " (item.author.name)
                        @if let Some(label) = &item.label { ". " (language.pick("Versión", "Version")) " " (label) }
                    }
                }
            }
        }
    }
}

async fn sheet(
    State(server): Shared,
    headers: HeaderMap,
    Path((name, code)): Path<(String, String)>,
) -> Response {
    let Some(language) = Language::named(&name) else {
        return missing(Language::of(&headers));
    };
    let call = Call::Publication { code };
    let found = asked(language, server, call, |reply| match reply {
        Reply::Publication(found) if found.item.kind == Kind::Mod => Some(found),
        _ => None,
    });
    let found = match found.await {
        Ok(found) => found,
        Err(response) => return response,
    };
    let Publication {
        item,
        sheet: Some(sheet),
        ..
    } = &*found
    else {
        return missing(language);
    };
    let place = format!("/mods/{}", item.code);
    let says: String = item.summary.chars().take(200).collect();
    let content = html! {
        article {
            h1 { (item.title) }
            p.aside {
                (language.pick("Publicado por", "Published by")) " " (item.author.name)
                ". " (day(item.published_at))
            }
            @if !found.images.is_empty() {
                div.pictures { @for image in &found.images {
                    img src={ "/v1/images/" (image) } alt=(language.pick("Captura del mod", "Picture of the mod"));
                } }
            }
            p.written { (item.summary) }
            (get_it(language, item, sheet))
            (facts(language, sheet))
            (versions(language, &found))
        }
    };
    page(
        StatusCode::OK,
        PAGE_KEPT,
        whole(language, &place, &item.title, &says, found.listed, content),
    )
}

fn get_it(language: Language, item: &Item, sheet: &Sheet) -> Html {
    let t = |spanish, english| language.pick(spanish, english);
    html! {
        section.panel {
            @if sheet.file.is_some() {
                h2 { (t("Cómo instalarlo", "How to install it")) }
                p { (t("En GummiHub, abre Explorar y escribe este código:", "In GummiHub, open Explore and type this code:")) }
                p.code { (item.code) }
                p.aside {
                    (t(
                        "El equipo de revisión lo ha analizado y probado. Eso reduce el riesgo, pero no garantiza que sea seguro.",
                        "The review team has scanned and tried it. That lowers the risk, but does not guarantee that it is safe.",
                    ))
                }
                @if sheet.report.as_ref().is_some_and(|report| !report.code.is_empty()) {
                    p { strong { (t("Lleva código.", "It has code.")) } " "
                        (t("GummiHub te pedirá permiso antes de usarlo.", "GummiHub will ask you before using it.")) }
                }
                p { a href={ "/" (language.name()) "#download" } { (t("¿No tienes GummiHub?", "Do you not have GummiHub?")) } }
            } @else {
                h2 { (t("Está en otra página", "It is on another page")) }
                p { (t(
                    "La red no tiene permiso para repartirlo, así que solo lo enlaza. Nadie ha revisado ese archivo.",
                    "The network has no permission to distribute it, so it only links to it. Nobody has reviewed that file.",
                )) }
            }
        }
    }
}

fn facts(language: Language, sheet: &Sheet) -> Html {
    let t = |spanish, english| language.pick(spanish, english);
    html! {
        dl {
            dt { (t("Versión", "Version")) } dd { (sheet.version) }
            dt { (t("Autoría", "Authors")) } dd.written { (sheet.authors) }
            dt { (t("Permiso", "Permission")) }
            dd.written {
                (match sheet.permission {
                    Permission::Own => t("Lo ha hecho quien lo publica", "Made by whoever publishes it"),
                    Permission::Granted => t("Su autor permite compartirlo", "Its author allows sharing it"),
                    Permission::LinkOnly => t("Solo se enlaza su página", "Only its page is linked"),
                })
                @if !sheet.permission_note.is_empty() { "\n" (sheet.permission_note) }
            }
            // Someone wrote it, so it is not followed by whoever ranks pages.
            @if let Some(address) = sheet.page.as_ref().filter(|page| page.starts_with("https://")) {
                dt { (t("Página", "Page")) }
                dd { a href=(address) rel="nofollow ugc noopener noreferrer" { (address) } }
            }
            @if !sheet.needs.is_empty() {
                dt { (t("Necesita", "Needs")) }
                dd { ul { @for need in &sheet.needs { li {
                    @match &need.code {
                        Some(code) => a href={ "/" (language.name()) "/mods/" (code) } { (need.name) },
                        None => (need.name)
                    }
                } } } }
            }
            @if let Some(file) = &sheet.file {
                dt { (t("Archivo", "File")) } dd { (file.name) ", " (size(language, file.size)) }
                dt { "SHA-256" } dd.hash { (file.sha256) }
            }
        }
    }
}

fn versions(language: Language, found: &Publication) -> Html {
    let seen = found
        .versions
        .iter()
        .filter(|version| version.state == Stage::Approved);
    let told: Vec<_> = seen.filter(|version| !version.notes.is_empty()).collect();
    html! {
        @if !told.is_empty() {
            h2 { (language.pick("Cambios", "Changes")) }
            @for version in told {
                h3 {
                    (version.label.clone().unwrap_or_else(|| version.number.to_string()))
                    " " span.aside { (day(version.at)) }
                }
                p.written { (version.notes) }
            }
        }
    }
}

/// `place` is what comes after the language, to change it without leaving the page.
fn whole(
    language: Language,
    place: &str,
    title: &str,
    says: &str,
    listed: bool,
    content: Html,
) -> Html {
    let t = |spanish, english| language.pick(spanish, english);
    let home = format!("/{}", language.name());
    html! {
        (DOCTYPE)
        html lang=(language.name()) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width";
                meta name="color-scheme" content="dark light";
                title { (title) @if !title.starts_with("GummiHub") { " · GummiHub" } }
                meta name="description" content=(says);
                meta property="og:title" content=(title);
                meta property="og:description" content=(says);
                @if !listed { meta name="robots" content="noindex"; }
                link rel="icon" href="/favicon.svg" type="image/svg+xml";
                link rel="stylesheet" href="/site.css";
                @for other in Language::ALL {
                    link rel="alternate" hreflang=(other.name()) href={ "/" (other.name()) (place) };
                }
            }
            body {
                a.skip href="#content" { (t("Saltar al contenido", "Skip to the content")) }
                header {
                    a.logo href=(home) {
                        picture {
                            source srcset="/pictures/brand/logo-light.svg" media="(prefers-color-scheme: light)";
                            img src="/pictures/brand/logo-dark.svg" alt="GummiHub" width="168" height="32";
                        }
                    }
                    nav {
                        a href={ (home) "/mods" } { "Mods" }
                        a href={ (home) "#download" } { (t("Descargar", "Download")) }
                        @for other in Language::ALL { @if other != language {
                            a href={ "/" (other.name()) (place) } hreflang=(other.name()) lang=(other.name()) {
                                (other.pick("Español", "English"))
                            }
                        } }
                    }
                }
                main #content { (content) }
                footer {
                    p { (t(
                        "Proyecto de aficionados, sin relación con Square Enix ni Disney.",
                        "A fan project, not related to Square Enix or Disney.",
                    )) }
                    p {
                        a href={ (home) "/rules" } { (t("Normas", "Rules")) } " · "
                        a href={ (home) "/privacy" } { (t("Privacidad", "Privacy")) } " · "
                        a href=(PROJECT) { (t("Código fuente", "Source code")) } " · "
                        a href={ (PROJECT) "/security" } { (t("Avisar de un problema de seguridad", "Report a security problem")) }
                    }
                }
            }
        }
    }
}

fn size(language: Language, bytes: u64) -> String {
    let (value, unit) = match bytes as f64 {
        bytes if bytes < 1e6 => (bytes / 1e3, "kB"),
        bytes => (bytes / 1e6, "MB"),
    };
    let text = format!("{value:.1} {unit}");
    language.pick(text.replace('.', ","), text)
}

/// The day of an instant, as `2026-12-26`.
fn day(at: i64) -> Html {
    // The years begin in March, so that the 29th of February is the last day.
    let days = at.div_euclid(24 * 3600) + 719_468;
    let era = days.div_euclid(146_097);
    let day = days.rem_euclid(146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let (month, next) = if month < 10 {
        (month + 3, 0)
    } else {
        (month - 9, 1)
    };
    let text = format!("{}-{month:02}-{day:02}", year + era * 400 + next);
    html! { time datetime=(text) { (text) } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_is_told_from_an_instant() {
        for (at, text) in [
            (0, "1970-01-01"),
            (951_782_400, "2000-02-29"),
            (1_798_329_599, "2026-12-26"),
            (1_798_329_600, "2026-12-27"),
        ] {
            assert!(day(at).into_string().contains(text), "{text}");
        }
    }

    #[test]
    fn the_language_is_the_first_that_the_browser_asks_for() {
        for (asked, name) in [
            ("es-ES,es;q=0.9,en;q=0.8", "es"),
            ("fr, en;q=0.5", "en"),
            ("ñ", "en"),
            ("", "en"),
        ] {
            let mut headers = HeaderMap::new();
            headers.insert(
                header::ACCEPT_LANGUAGE,
                header::HeaderValue::from_bytes(asked.as_bytes()).unwrap(),
            );
            assert_eq!(Language::of(&headers).name(), name, "{asked}");
        }
    }
}
