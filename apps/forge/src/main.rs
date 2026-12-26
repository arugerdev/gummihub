//! Command line of GummiForge. The work is done by `gummi-forge`, which the interface of
//! GummiHub also uses. Exit codes: 0 done, 1 not possible or with errors, 2 wrong use.

mod shelf;
mod texts;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gummi_core::{Language, Problem};
use gummi_forge::{
    Comparison, Diagnostic, Draft, Finding, ForgeError, Severity, Template, build, check,
    conflicts, create, file_name, has_errors, prepare, rehearse, suggest_id,
};
use lexopt::prelude::{Long, Short, Value, ValueExt};
use texts::Texts;

/// Of each finding. The number of the rest is said.
const MAX_LISTED: usize = 10;

const OPTIONS: [&str; 10] = [
    "template",
    "id",
    "name",
    "version",
    "requires",
    "incompatible",
    "forget",
    "in",
    "output",
    "force",
];

/// Each command with the options it uses.
const COMMANDS: [(&str, &[&str]); 7] = [
    (
        "new",
        &[
            "template",
            "id",
            "name",
            "version",
            "requires",
            "incompatible",
        ],
    ),
    (
        "describe",
        &[
            "id",
            "name",
            "version",
            "requires",
            "incompatible",
            "forget",
        ],
    ),
    ("check", &[]),
    ("conflicts", &[]),
    ("try", &["in"]),
    ("build", &["output", "force"]),
    ("install", &[]),
];

enum Failure {
    /// The command is not written well.
    Usage(String),
    Forge(ForgeError),
    Shelf(shelf::ShelfError),
    /// Already explained.
    Found,
}

impl From<ForgeError> for Failure {
    fn from(error: ForgeError) -> Self {
        Self::Forge(error)
    }
}

impl From<lexopt::Error> for Failure {
    fn from(error: lexopt::Error) -> Self {
        Self::Usage(error.to_string())
    }
}

#[derive(Default)]
struct Options {
    command: Option<String>,
    /// The ones that were written, to refuse those that the command would ignore.
    given: Vec<&'static str>,
    paths: Vec<PathBuf>,
    output: Option<PathBuf>,
    folder: Option<PathBuf>,
    force: bool,
    template: Option<String>,
    id: Option<String>,
    name: Option<String>,
    version: Option<String>,
    requires: Vec<(String, String)>,
    incompatible: Vec<String>,
    drop: Vec<String>,
}

fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let texts = Texts(language(&arguments));
    match run(arguments, texts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Found) => ExitCode::from(1),
        Err(Failure::Usage(detail)) => {
            eprintln!("{detail}\n\n{}", texts.see_help());
            ExitCode::from(2)
        }
        Err(Failure::Shelf(error)) => {
            eprintln!("{}", texts.shelf(&error));
            ExitCode::from(1)
        }
        Err(Failure::Forge(ForgeError::HasErrors {
            project,
            diagnostics,
        })) => {
            println!("{}\n", project.display());
            show(&diagnostics, texts);
            eprintln!("{}", texts.has_errors());
            ExitCode::from(1)
        }
        Err(Failure::Forge(error)) => {
            eprintln!("{}", texts.error(&error));
            ExitCode::from(1)
        }
    }
}

/// Known before anything else, so that even the mistakes are explained in it.
fn language(arguments: &[OsString]) -> Language {
    let chosen = arguments.iter().enumerate().find_map(|(place, argument)| {
        let argument = argument.to_str()?;
        if argument == "--lang" {
            return arguments.get(place + 1)?.to_str();
        }
        argument.strip_prefix("--lang=")
    });
    chosen.and_then(Language::from_code).unwrap_or_default()
}

fn run(arguments: Vec<OsString>, texts: Texts) -> Result<(), Failure> {
    let mut options = Options::default();
    let mut parser = lexopt::Parser::from_args(arguments);
    while let Some(argument) = parser.next()? {
        let written = match &argument {
            Short('o') => Some("output"),
            Long(name) => OPTIONS.iter().find(|known| *known == name).copied(),
            _ => None,
        };
        options.given.extend(written);
        match argument {
            Short('h') | Long("help") => {
                println!("{}", texts.help());
                return Ok(());
            }
            Short('V') | Long("version") if options.command.is_none() => {
                println!("gummiforge {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            Long("lang") => {
                let code = parser.value()?.string()?;
                if Language::from_code(&code).is_none() {
                    return Err(Failure::Usage(texts.unknown_language(&code)));
                }
            }
            Short('o') | Long("output") => options.output = Some(parser.value()?.into()),
            Long("in") => options.folder = Some(parser.value()?.into()),
            Long("force") => options.force = true,
            Long("template") => options.template = Some(parser.value()?.string()?),
            Long("id") => options.id = Some(parser.value()?.string()?),
            Long("name") => options.name = Some(parser.value()?.string()?),
            Long("version") => options.version = Some(parser.value()?.string()?),
            Long("requires") => {
                let text = parser.value()?.string()?;
                let Some((id, range)) = text.split_once('@') else {
                    return Err(Failure::Usage(texts.bad_requirement(&text)));
                };
                if options.requires.iter().any(|(known, _)| known == id) {
                    return Err(Failure::Usage(texts.repeated_requirement(id)));
                }
                options.requires.push((id.into(), range.into()));
            }
            Long("incompatible") => options.incompatible.push(parser.value()?.string()?),
            Long("forget") => options.drop.push(parser.value()?.string()?),
            Value(value) if options.command.is_none() => {
                options.command = Some(value.string()?);
            }
            Value(value) => options.paths.push(value.into()),
            other => return Err(other.unexpected().into()),
        }
    }
    let Some(command) = options.command.take() else {
        println!("{}", texts.help());
        return Ok(());
    };
    let Some((_, accepted)) = COMMANDS.iter().find(|(name, _)| *name == command) else {
        return Err(Failure::Usage(texts.unknown_command(&command)));
    };
    if let Some(ignored) = options.given.iter().find(|name| !accepted.contains(name)) {
        return Err(Failure::Usage(texts.not_an_option(ignored, &command)));
    }
    match (command.as_str(), options.paths.as_slice()) {
        ("new", [folder]) => new(folder, &options, texts),
        ("describe", [project]) => describe(project, &options, texts),
        ("check", [project]) => examine(project, texts),
        ("conflicts", [source, others @ ..]) if !others.is_empty() => {
            compare(source, others, texts)
        }
        ("try", [source]) => attempt(source, options.folder.as_deref(), texts),
        ("build", [project]) => pack(project, &options, texts),
        ("install", [package]) => install(package, texts),
        _ => Err(Failure::Usage(texts.wrong_paths(&command))),
    }
}

fn new(folder: &Path, options: &Options, texts: Texts) -> Result<(), Failure> {
    let name = options.template.as_deref().unwrap_or("content");
    let template = Template::from_name(name);
    let template = template.ok_or_else(|| Failure::Usage(texts.unknown_template(name)))?;
    let mut draft = Draft {
        version: "1.0.0".into(),
        ..Draft::default()
    };
    // The folder is a good first name for the mod.
    let place = folder.file_name().unwrap_or_default().to_string_lossy();
    draft.name = place.into_owned();
    draft.id = suggest_id(options.name.as_deref().unwrap_or(&draft.name));
    fill(&mut draft, options);
    create(folder, template, &draft, texts.0)?;
    println!("{}", texts.created(folder));
    Ok(())
}

fn fill(draft: &mut Draft, options: &Options) {
    for (value, field) in [
        (&options.id, &mut draft.id),
        (&options.name, &mut draft.name),
        (&options.version, &mut draft.version),
    ] {
        if let Some(value) = value {
            field.clone_from(value);
        }
    }
    for id in &options.drop {
        draft.requires.remove(id);
        draft.incompatible.remove(id);
    }
    draft.requires.extend(options.requires.iter().cloned());
    draft
        .incompatible
        .extend(options.incompatible.iter().cloned());
}

fn describe(project: &Path, options: &Options, texts: Texts) -> Result<(), Failure> {
    let before = Draft::read(project)?;
    let mut draft = before.clone();
    fill(&mut draft, options);
    if draft != before {
        draft.save(project)?;
    }
    if draft == Draft::default() {
        println!("{}", texts.not_described());
    } else {
        println!("{}", texts.description(&draft));
    }
    Ok(())
}

fn examine(project: &Path, texts: Texts) -> Result<(), Failure> {
    let report = check(project)?;
    show(&report.diagnostics, texts);
    if report.has_errors() {
        println!("{}", texts.has_errors());
        return Err(Failure::Found);
    }
    println!("{}", texts.contents());
    for item in report.items() {
        println!("  {}", texts.item(&item));
    }
    println!("\n{}", texts.ready());
    Ok(())
}

fn show(diagnostics: &[Diagnostic], texts: Texts) {
    for diagnostic in diagnostics {
        let severity = diagnostic.finding.severity();
        let (problem, solution) = diagnostic.finding.explain(texts.0);
        println!("{}: {problem}", severity.label(texts.0));
        for path in diagnostic.paths.iter().take(MAX_LISTED) {
            println!("    {path}");
        }
        if diagnostic.paths.len() > MAX_LISTED {
            println!("    {}", texts.more(diagnostic.paths.len() - MAX_LISTED));
        }
        println!("  → {solution}\n");
    }
}

fn compare(source: &Path, others: &[PathBuf], texts: Texts) -> Result<(), Failure> {
    let Comparison { clashes, repeated } = conflicts(source, others)?;
    for name in &repeated {
        println!("{}\n", texts.repeated(name));
    }
    let is_need = |problem: &&Problem| {
        matches!(
            problem,
            Problem::NeedsLoader { .. } | Problem::Requires { found: None, .. }
        )
    };
    let (needs, problems): (Vec<_>, Vec<_>) = clashes.problems.iter().partition(is_need);
    for (other, files) in &clashes.overlaps {
        println!("{}", texts.overlap(other, files.len()));
        for file in files.iter().take(MAX_LISTED) {
            println!("    {file}");
        }
        if files.len() > MAX_LISTED {
            println!("    {}", texts.more(files.len() - MAX_LISTED));
        }
        println!("  → {}\n", texts.overlap_solution());
    }
    for problem in &problems {
        println!("{}", texts.problem(problem));
    }
    if clashes.overlaps.is_empty() && problems.is_empty() && repeated.is_empty() {
        println!("{}", texts.no_conflicts());
    }
    for need in needs {
        println!("{}", texts.problem(need));
    }
    Ok(())
}

/// What the author could miss when they do not look at the report.
fn show_left_out(source: &Path, texts: Texts) -> Result<(), Failure> {
    if source.is_dir() {
        let mut diagnostics = check(source)?.diagnostics;
        diagnostics.retain(|known| known.finding == Finding::LeftOut);
        show(&diagnostics, texts);
    }
    Ok(())
}

fn attempt(source: &Path, folder: Option<&Path>, texts: Texts) -> Result<(), Failure> {
    let rehearsal = rehearse(source, folder)?;
    show_left_out(source, texts)?;
    println!("{}", texts.would_install());
    for (path, size) in &rehearsal.files {
        println!("  {path}  ({})", texts.size(*size));
    }
    println!("\n{}", texts.rehearsed(folder));
    for problem in &rehearsal.problems {
        println!("{}", texts.problem(problem));
    }
    Ok(())
}

fn pack(project: &Path, options: &Options, texts: Texts) -> Result<(), Failure> {
    let report = check(project)?;
    let Some(manifest) = report.manifest.as_ref().filter(|_| !report.has_errors()) else {
        return Err(has_errors(project, report).into());
    };
    let warnings: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|known| known.finding.severity() == Severity::Warning)
        .cloned()
        .collect();
    show(&warnings, texts);
    let output = match &options.output {
        Some(folder) if folder.is_dir() => folder.join(file_name(manifest)),
        Some(output) => output.clone(),
        None => {
            // Next to the project: inside it would be part of the next package.
            let place = std::path::absolute(project).unwrap_or_else(|_| project.to_owned());
            place.with_file_name(file_name(manifest))
        }
    };
    let built = build(project, &output, options.force)?;
    println!("{}", texts.built(&built));
    Ok(())
}

fn install(source: &Path, texts: Texts) -> Result<(), Failure> {
    let (package, _keep) = prepare(source)?;
    show_left_out(source, texts)?;
    let imported = shelf::add(&package).map_err(Failure::Shelf)?;
    for item in &imported {
        println!("{}", texts.installed(item));
    }
    println!("{}", texts.installed_note());
    Ok(())
}
