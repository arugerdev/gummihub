import { Compass, Library, Package, SquareArrowRight, type LucideIcon } from "lucide-react";
import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import { NETWORK_VIEWS, useHub, type View } from "../hub";
import { useText } from "../i18n";

interface Result {
  key: string;
  label: string;
  detail: string;
  open: () => void;
}

const PER_GROUP = 6;
const PLACES: View[] = ["home", "profiles", "explore", "create", "downloads", "settings"];

/** Finds a profile, a mod or a part of GummiHub from anywhere. */
export function SearchPalette({ onClose }: { onClose: () => void }) {
  const { t, language } = useText();
  const { library, network, show, go, openProfile, preferences, hasNetwork } = useHub();
  const [text, setText] = useState("");
  const [at, setAt] = useState(0);
  const dialog = useRef<HTMLDialogElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const id = useId();
  useLayoutEffect(() => {
    const element = dialog.current;
    element?.showModal();
    return () => {
      element?.close();
    };
  }, []);
  useEffect(() => {
    list.current?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  }, [at]);

  const plain = (words: string) =>
    words
      .toLocaleLowerCase(language)
      .normalize("NFD")
      .replace(/\p{Diacritic}/gu, "");
  const words = plain(text).split(/\s+/).filter(Boolean);
  const pick = (results: Result[]) =>
    results
      .filter(({ label, detail }) =>
        words.every((word) => plain(`${label} ${detail}`).includes(word)),
      )
      .slice(0, PER_GROUP);

  const content = library.content;
  const groups: { title: string; icon: LucideIcon; results: Result[] }[] = [
    {
      title: t.views.profiles,
      icon: Library,
      results: pick(
        (content?.profiles ?? []).map((profile) => ({
          key: `profile-${String(profile.id)}`,
          label: profile.name,
          detail: t.modsOf(profile.total, profile.mods.length),
          open: () => {
            openProfile(profile.id);
          },
        })),
      ),
    },
    {
      title: t.yourMods,
      icon: Package,
      results: pick(
        (content?.mods ?? []).map((mod) => ({
          key: `mod-${String(mod.id)}`,
          label: mod.name,
          detail: mod.enabled ? t.on : t.off,
          open: () => {
            go("profile");
            show({ kind: "mod", id: mod.id });
          },
        })),
      ),
    },
    {
      title: t.views.explore,
      icon: Compass,
      // Nobody expects hundreds of mods that they do not have before writing something.
      results:
        words.length === 0 || !hasNetwork
          ? []
          : pick(
              (network.explore?.entries ?? []).map((entry) => ({
                key: `entry-${String(entry.source)}-${entry.project}`,
                label: entry.name,
                detail: t.by(entry.author),
                open: () => {
                  go("explore");
                  show({ kind: "entry", provider: entry.provider, project: entry.project });
                },
              })),
            ),
    },
    {
      title: t.navigation,
      icon: SquareArrowRight,
      results: pick(
        PLACES.filter(
          (view) =>
            (hasNetwork || !NETWORK_VIEWS.includes(view)) &&
            (view !== "create" || preferences.createMods),
        ).map((view) => ({
          key: view,
          label: t.views[view],
          detail: "",
          open: () => {
            go(view);
          },
        })),
      ),
    },
  ];
  const all = groups.flatMap((group) => group.results);
  const current = all[Math.min(at, all.length - 1)];
  const choose = (result: Result | undefined) => {
    if (!result) return;
    onClose();
    result.open();
  };

  return (
    <dialog
      ref={dialog}
      className="dialog search"
      aria-label={t.searchAll}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onPointerDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div className="dialog-body">
        <input
          type="text"
          role="combobox"
          aria-expanded="true"
          aria-controls={`${id}-list`}
          aria-autocomplete="list"
          aria-activedescendant={current && `${id}-${current.key}`}
          aria-label={t.searchAll}
          placeholder={t.searchAll}
          spellCheck={false}
          value={text}
          onChange={(event) => {
            setText(event.target.value);
            setAt(0);
          }}
          onKeyDown={(event) => {
            const last = Math.max(all.length - 1, 0);
            if (event.key === "ArrowDown") setAt(at >= last ? 0 : at + 1);
            else if (event.key === "ArrowUp") setAt(at <= 0 ? last : at - 1);
            else if (event.key === "Enter") choose(current);
            else return;
            event.preventDefault();
          }}
        />
        <div
          className="search-results"
          role="listbox"
          id={`${id}-list`}
          aria-label={t.searchAll}
          ref={list}
        >
          {groups.map(
            (group) =>
              group.results.length > 0 && (
                <div key={group.title} role="group" aria-label={group.title}>
                  <p role="presentation">{group.title}</p>
                  {group.results.map((result) => (
                    <div
                      key={result.key}
                      id={`${id}-${result.key}`}
                      role="option"
                      aria-selected={result === current}
                      onPointerMove={() => {
                        setAt(all.indexOf(result));
                      }}
                      onClick={() => {
                        choose(result);
                      }}
                    >
                      <group.icon aria-hidden="true" />
                      <span className="row-main">{result.label}</span>
                      <span className="aside">{result.detail}</span>
                    </div>
                  ))}
                </div>
              ),
          )}
        </div>
        <p role="status" className={all.length > 0 ? "visually-hidden" : "aside"}>
          {all.length > 0 ? t.resultCount(all.length) : t.noResults}
        </p>
      </div>
    </dialog>
  );
}
