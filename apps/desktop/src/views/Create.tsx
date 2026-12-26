import { FolderOpen, FolderPlus, RefreshCw } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import {
  addProject,
  asFailure,
  buildProject,
  createProject,
  describeProject,
  loadProject,
  openProject,
  projectConflicts,
  rehearseProject,
  showProject,
  type BuiltPackage,
  type Clashes,
  type Description,
  type Explained,
  type Failure,
  type Problem,
  type Project,
  type Rehearsal,
} from "../ipc";
import { Tabs } from "../ui/Tabs";
import { DescriptionForm } from "./DescriptionForm";
import { FailureText } from "./FailureText";
import { NewProject } from "./NewProject";
import { ProblemList } from "./Problems";
import { fileSize } from "./format";

type Result =
  | { kind: "conflicts"; clashes: Clashes }
  | { kind: "rehearsed"; rehearsal: Rehearsal }
  | { kind: "built"; built: BuiltPackage }
  /** `reading` if it was the project what could not be read. */
  | { kind: "failed"; failure: Failure; reading: boolean };

const STEPS = ["description", "files", "package"] as const;
type Step = (typeof STEPS)[number];

/** From an idea to a package that others can import. */
export function Create({ visible }: { visible: boolean }) {
  const hub = useHub();
  const [step, setStep] = useState<Step>("description");
  const { t, language } = useText();
  const [project, setProject] = useState<Project | null>(null);
  const [creating, setCreating] = useState(false);
  const [working, setWorking] = useState(false);
  const [result, setResult] = useState<Result | null>(null);
  /** What was wrong with the last description that was sent. */
  const [invalid, setInvalid] = useState<Explained[]>([]);
  const [edited, setEdited] = useState(false);
  /** Changes when the form has to start again from what is saved. */
  const [revision, setRevision] = useState(0);
  // Requests go one at a time, because the project that is open may change with each.
  const occupied = useRef(false);
  const typed = useRef(false);
  const saved = useRef("");

  const noteEdited = useCallback((next: boolean) => {
    typed.current = next;
    setEdited(next);
  }, []);
  const startForm = useCallback(() => {
    setInvalid([]);
    setRevision((last) => last + 1);
  }, []);
  /** Returns whether the description is not the one that was known. */
  const adopt = useCallback((next: Project) => {
    const description = JSON.stringify([next.folder, next.description]);
    const changed = description !== saved.current;
    saved.current = description;
    setProject(next);
    return changed;
  }, []);
  const run = useCallback(async (request: () => Promise<Result | null>) => {
    if (occupied.current) return;
    occupied.current = true;
    setWorking(true);
    setResult(null);
    try {
      setResult(await request());
    } catch (error) {
      setResult({ kind: "failed", failure: asFailure(error), reading: false });
    } finally {
      occupied.current = false;
      setWorking(false);
    }
  }, []);

  /** Reads the open project again. What was typed stays. */
  const reload = useCallback(async () => {
    if (occupied.current) return;
    occupied.current = true;
    setWorking(true);
    try {
      const found = await loadProject(language);
      if (found && adopt(found) && !typed.current) startForm();
      // The profile may be another one, and this problem is over.
      setResult((last) =>
        last?.kind === "conflicts" || (last?.kind === "failed" && last.reading) ? null : last,
      );
    } catch (error) {
      setResult({ kind: "failed", failure: asFailure(error), reading: true });
    } finally {
      occupied.current = false;
      setWorking(false);
    }
  }, [language, adopt, startForm]);

  // The author changes the files with other programs, so it is read each time.
  useEffect(() => {
    if (visible) queueMicrotask(() => void reload());
  }, [visible, reload]);

  const read = (request: () => Promise<Project | null>) =>
    run(async () => {
      const found = await request();
      if (found) {
        adopt(found);
        startForm();
        setCreating(false);
        setStep("description");
      }
      return null;
    });

  const create = (template: string, description: Description) =>
    run(async () => {
      const outcome = await createProject(language, t.forge.createTitle, template, description);
      if (outcome?.kind === "done") {
        adopt(outcome.project);
        startForm();
        setCreating(false);
        // The description is done, and now it needs something inside.
        setStep("files");
      }
      if (outcome?.kind === "invalid") setInvalid(outcome.problems);
      return null;
    });
  /** Resolves to what was saved, if it was. */
  const describe = async (description: Description) => {
    let done: Description | null = null;
    await run(async () => {
      const outcome = await describeProject(language, description);
      if (outcome.kind === "done") {
        adopt(outcome.project);
        done = outcome.project.description;
      }
      setInvalid(outcome.kind === "invalid" ? outcome.problems : []);
      return null;
    });
    return done;
  };

  /** Whether another project can take the place of this one without losing what was typed. */
  const free = !working && !edited && !creating;
  const usable = project?.ready === true && !edited && !working;
  return (
    <>
      <header className="heading">
        <h1>{t.views.create}</h1>
        <div className="actions">
          <button
            type="button"
            className={project ? undefined : "primary"}
            aria-disabled={!free}
            onClick={() => {
              if (!free) return;
              setInvalid([]);
              setResult(null);
              setCreating(true);
            }}
          >
            <FolderPlus aria-hidden="true" />
            {t.forge.newProject}
          </button>
          <button
            type="button"
            aria-disabled={!free}
            onClick={() => {
              if (free) void read(() => openProject(language, t.forge.openTitle));
            }}
          >
            <FolderOpen aria-hidden="true" />
            {t.forge.openProject}
          </button>
        </div>
      </header>
      {edited && <p className="aside">{t.forge.unsaved}</p>}

      {creating ? (
        <NewProject
          busy={working}
          problems={invalid}
          onSubmit={(template, description) => void create(template, description)}
          onCancel={() => {
            setInvalid([]);
            setCreating(false);
          }}
        />
      ) : (
        !project &&
        !working && (
          <div className="empty">
            <p>{t.forge.intro}</p>
          </div>
        )
      )}
      <p role="status" className="aside" hidden={!working}>
        {working && t.forge.working}
      </p>
      {result?.kind === "failed" && <Outcome result={result} />}

      {project && !creating && (
        <>
          <section className="row">
            <div className="row-main">
              <h2>{project.description.name || t.forge.unnamed}</h2>
              <p className="path aside">{project.folder}</p>
            </div>
            <button
              type="button"
              aria-disabled={working}
              onClick={() =>
                void run(async () => {
                  await showProject();
                  return null;
                })
              }
            >
              <FolderOpen aria-hidden="true" />
              {t.forge.showFolder}
            </button>
          </section>
          <div className="stack steps">
            <Tabs<Step>
              label={t.forge.steps.label}
              tabs={STEPS.map((id) => ({ id, label: t.forge.steps[id] }))}
              value={step}
              onChange={setStep}
            >
              {/* What was typed stays in the other steps. */}
              <div hidden={step !== "description"}>
                <DescriptionForm
                  key={revision}
                  initial={project.description}
                  busy={working}
                  problems={invalid}
                  onEdited={noteEdited}
                  onDiscard={startForm}
                  onSubmit={describe}
                />
              </div>
              {step === "files" && (
                <>
                  <p>{t.forge.filesBody}</p>
                  <div className="actions">
                    <button
                      type="button"
                      aria-disabled={working}
                      onClick={() => {
                        setResult(null);
                        void reload();
                      }}
                    >
                      <RefreshCw aria-hidden="true" />
                      {t.checkAgain}
                    </button>
                  </div>
                  <Findings project={project} />
                  <Contents project={project} />
                </>
              )}
              {step === "package" && (
                <>
                  <p role="status" className={project.ready && !edited ? undefined : "warning"}>
                    {edited
                      ? t.forge.saveFirst
                      : project.ready
                        ? t.forge.noErrors
                        : t.forge.solveFirst}
                  </p>
                  <ul className="rows">
                    <Action
                      label={t.forge.conflicts}
                      note={t.forge.conflictsNote}
                      enabled={usable}
                      onUse={() =>
                        void run(async () => ({
                          kind: "conflicts",
                          clashes: await projectConflicts(),
                        }))
                      }
                    />
                    <Action
                      label={t.forge.rehearse}
                      note={t.forge.rehearseNote}
                      enabled={usable}
                      onUse={() =>
                        void run(async () => ({
                          kind: "rehearsed",
                          rehearsal: await rehearseProject(),
                        }))
                      }
                    />
                    <Action
                      label={t.forge.add}
                      note={t.forge.addNote}
                      enabled={usable && !hub.busy}
                      onUse={() => {
                        hub.bringIn(addProject);
                        hub.go("profile");
                      }}
                    />
                    <Action
                      label={t.forge.build}
                      note={t.forge.buildNote}
                      primary
                      enabled={usable}
                      onUse={() =>
                        void run(async () => {
                          const built = await buildProject(t.forge.buildTitle);
                          return built && { kind: "built", built };
                        })
                      }
                    />
                  </ul>
                  {result && result.kind !== "failed" && <Outcome result={result} />}
                </>
              )}
            </Tabs>
          </div>
        </>
      )}
    </>
  );
}

interface ActionProps {
  label: string;
  note: string;
  enabled: boolean;
  primary?: boolean;
  onUse: () => void;
}

function Action({ label, note, enabled, primary = false, onUse }: ActionProps) {
  return (
    <li className="row">
      <p className="row-main">{note}</p>
      <button
        type="button"
        className={primary ? "primary" : undefined}
        aria-disabled={!enabled}
        onClick={() => {
          if (enabled) onUse();
        }}
      >
        {label}
      </button>
    </li>
  );
}

function Findings({ project }: { project: Project }) {
  const { t } = useText();
  const { diagnostics } = project;
  return (
    <section className="stack">
      <h2>{t.forge.review}</h2>
      <p>{project.ready ? t.forge.noErrors : t.forge.hasErrors}</p>
      {diagnostics.length > 0 && (
        <ul className="rows">
          {diagnostics.map((item, index) => (
            <li key={index} className="finding" data-severity={item.severity}>
              <p>
                <strong>{t.forge.severity[item.severity]}.</strong> {item.message}
              </p>
              <p className="aside">{item.solution}</p>
              <Paths paths={item.paths} count={item.count} />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

function Contents({ project }: { project: Project }) {
  const { t, language } = useText();
  return (
    <section className="panel">
      <h2>{t.forge.contents}</h2>
      {project.contents.length === 0 && <p className="aside">{t.forge.noContents}</p>}
      <ul>
        {project.contents.map((item) => (
          <li key={item.path} className="path">
            {item.path}{" "}
            <span className="aside">
              {item.packed === null
                ? fileSize(item.size, language)
                : t.forge.packed(item.packed, fileSize(item.size, language))}
            </span>
          </li>
        ))}
        <More shown={project.contents.length} count={project.contentCount} />
      </ul>
    </section>
  );
}

function Outcome({ result }: { result: Result }) {
  const { t, language } = useText();
  const place = useRef<HTMLElement>(null);
  useEffect(() => {
    place.current?.scrollIntoView({ block: "nearest" });
  }, [result]);
  if (result.kind === "failed") {
    return (
      <section className="notice" role="alert" ref={place}>
        <FailureText failure={result.failure} />
      </section>
    );
  }
  return (
    <section className="notice calm" role="status" ref={place}>
      {result.kind === "built" && (
        <>
          <h2>{t.forge.built}</h2>
          <p className="path">
            {result.built.file} ({fileSize(result.built.size, language)})
          </p>
          <p className="aside">{t.forge.builtNote}</p>
          <p className="path">SHA-256: {result.built.sha256}</p>
        </>
      )}
      {result.kind === "rehearsed" && (
        <>
          <h2>{t.forge.rehearsed}</h2>
          <p>{t.forge.rehearsedNote}</p>
          <ul>
            {result.rehearsal.files.map((file) => (
              <li key={file.path} className="path">
                {file.path} <span className="aside">{fileSize(file.size, language)}</span>
              </li>
            ))}
          </ul>
          <ProblemList problems={result.rehearsal.problems} />
        </>
      )}
      {result.kind === "conflicts" && <Conflicts clashes={result.clashes} />}
    </section>
  );
}

function Conflicts({ clashes }: { clashes: Clashes }) {
  const { t } = useText();
  const isNeed = (problem: Problem) =>
    problem.kind === "needsLoader" || (problem.kind === "requires" && problem.found === null);
  const problems = clashes.problems.filter((problem) => !isNeed(problem));
  return (
    <>
      <h2>{t.forge.conflictsTitle}</h2>
      {clashes.overlaps.length === 0 && problems.length === 0 && <p>{t.forge.noConflicts}</p>}
      <ProblemList problems={problems} />
      {clashes.overlaps.map((overlap, index) => (
        <div key={index}>
          <p>{t.forge.overlap(overlap.count, overlap.other)}</p>
          <Paths paths={overlap.files} count={overlap.count} />
        </div>
      ))}
      {clashes.overlaps.length > 0 && <p className="aside">{t.forge.overlapNote}</p>}
      <ProblemList problems={clashes.problems.filter(isNeed)} />
    </>
  );
}

function Paths({ paths, count }: { paths: string[]; count: number }) {
  if (paths.length === 0) return null;
  return (
    <ul>
      {paths.map((path) => (
        <li key={path} className="path">
          {path}
        </li>
      ))}
      <More shown={paths.length} count={count} />
    </ul>
  );
}

function More({ shown, count }: { shown: number; count: number }) {
  const { t } = useText();
  return count > shown && <li className="aside">{t.andMore(count - shown)}</li>;
}
