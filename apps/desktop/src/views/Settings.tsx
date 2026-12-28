import { Accessibility, Gamepad2, Library, Save, SlidersHorizontal } from "lucide-react";
import { useState, type ReactNode } from "react";
import { version } from "../../package.json";
import { openAbout, switchNetwork, type AboutPage } from "../community";
import { useHub } from "../hub";
import { useText } from "../i18n";
import {
  moveLibrary,
  openFolder,
  saveBackdrop,
  type LanguageCode,
  type MoveResult,
  type Overview,
  type Preferences,
} from "../ipc";
import { Tabs } from "../ui/Tabs";
import { choosePictureOf, forgetOwnBackdrop } from "../ui/picture";
import { GameSettings } from "./GameSettings";
import { Saves } from "./Saves";

const LANGUAGES: Record<LanguageCode, string> = { es: "Español", en: "English" };

export function Settings({ overview }: { overview: Overview }) {
  const { t } = useText();
  const { route, go } = useHub();
  const tabs = [
    { id: "general", label: t.tabs.general, icon: SlidersHorizontal },
    { id: "game", label: t.tabs.game, icon: Gamepad2 },
    { id: "library", label: t.tabs.library, icon: Library },
    { id: "saves", label: t.savesHeading, icon: Save },
    { id: "access", label: t.tabs.access, icon: Accessibility },
  ];
  const tab = tabs.find(({ id }) => id === route.tab)?.id ?? "general";
  return (
    <>
      <h1>{t.views.settings}</h1>
      <Tabs
        label={t.views.settings}
        tabs={tabs}
        value={tab}
        onChange={(next) => {
          go("settings", next);
        }}
      >
        {tab === "general" && <General overview={overview} />}
        {tab === "game" && <GameSettings overview={overview} />}
        {tab === "library" && <LibrarySettings />}
        {tab === "saves" && <Saves />}
        {tab === "access" && <Access />}
      </Tabs>
    </>
  );
}

function General({ overview }: { overview: Overview }) {
  const { t, language } = useText();
  const { changeLanguage, preferences, prefer, network, community, hasNetwork } = useHub();
  return (
    <div className="columns">
      <section className="panel">
        <h2>{t.look}</h2>
        <Choice
          label={t.languageHeading}
          value={language}
          options={LANGUAGES}
          onChange={changeLanguage}
        />
        <Choice
          label={t.theme}
          value={preferences.theme}
          options={t.themes}
          onChange={(theme) => {
            prefer({ theme });
          }}
        />
        <Choice
          label={t.startPage}
          value={preferences.startView}
          options={{ home: t.views.home, profiles: t.views.profiles, explore: t.views.explore }}
          onChange={(startView) => {
            prefer({ startView });
          }}
        />
        <Backdrop />
      </section>
      <section className="panel">
        <h2>{t.behaviour}</h2>
        <Switch
          label={t.minimizeOnPlay}
          on={preferences.minimizeOnPlay}
          onChange={(minimizeOnPlay) => {
            prefer({ minimizeOnPlay });
          }}
        />
        <Switch
          label={t.checkOnStart}
          note={t.checkOnStartNote}
          on={preferences.checkOnStart}
          onChange={(checkOnStart) => {
            prefer({ checkOnStart });
          }}
        />
        {hasNetwork && (
          <Switch
            label={t.createMods}
            note={t.createModsNote}
            on={preferences.createMods}
            onChange={(createMods) => {
              prefer({ createMods });
            }}
          />
        )}
      </section>
      <section className="panel">
        <h2>{t.networkHeading}</h2>
        {community.server !== undefined && (
          <Switch
            label={t.useNetwork}
            on={community.server !== null}
            onChange={(on) => {
              void network.ask(async () => {
                await switchNetwork(on);
                await community.reload();
              });
            }}
          />
        )}
        <p className="aside">{t.networkPrivacy}</p>
      </section>
      <section className="panel">
        <h2>{t.dataHeading}</h2>
        <p>{t.dataBody}</p>
        <p className="path aside">{overview.settingsPath}</p>
      </section>
      <About />
    </div>
  );
}

// The licences are only next to the program once it is installed.
const ABOUT: AboutPage[] = import.meta.env.DEV
  ? ["rules", "privacy", "source"]
  : ["rules", "privacy", "source", "licences"];

function About() {
  const { t, language } = useText();
  const { network } = useHub();
  return (
    <section className="panel">
      <h2>{t.about.title}</h2>
      <p>{t.about.version(version)}</p>
      <p className="aside">{t.about.fanMade}</p>
      <div className="actions">
        {ABOUT.map((page) => (
          <button
            key={page}
            type="button"
            className="link"
            onClick={() => void network.ask(() => openAbout(page, language === "en"))}
          >
            {t.about.pages[page]}
          </button>
        ))}
      </div>
    </section>
  );
}

/** What is behind the start page. */
function Backdrop() {
  const { t } = useText();
  const { preferences, prefer, network } = useHub();
  const choose = () => {
    void network.ask(async () => {
      const picture = await choosePictureOf(t.choosePictureTitle, 1920, 1080);
      if (picture === null) return;
      await saveBackdrop(picture);
      forgetOwnBackdrop();
      prefer({ backdrop: "picture" });
    });
  };
  return (
    <>
      <Choice
        label={t.backdrop}
        value={preferences.backdrop}
        options={t.backdrops}
        onChange={(backdrop) => {
          if (backdrop === "picture") choose();
          else prefer({ backdrop });
        }}
      />
      {preferences.backdrop === "picture" && (
        <div className="actions">
          <button type="button" className="small" onClick={choose}>
            {t.otherPicture}
          </button>
        </div>
      )}
    </>
  );
}

function Access() {
  const { t } = useText();
  const { preferences, prefer } = useHub();
  return (
    <section className="panel">
      <h2>{t.tabs.access}</h2>
      <Choice<Preferences["textSize"]>
        label={t.textSize}
        value={preferences.textSize}
        options={t.textSizes}
        onChange={(textSize) => {
          prefer({ textSize });
        }}
      />
      <Switch
        label={t.contrast}
        note={t.contrastNote}
        on={preferences.contrast}
        onChange={(contrast) => {
          prefer({ contrast });
        }}
      />
      <Switch
        label={t.lessMotion}
        note={t.lessMotionNote}
        on={preferences.lessMotion}
        onChange={(lessMotion) => {
          prefer({ lessMotion });
        }}
      />
      <p className="aside">{t.keyboardNote}</p>
    </section>
  );
}

function LibrarySettings() {
  const { t } = useText();
  const hub = useHub();
  const { content, failure } = hub.library;
  const [moved, setMoved] = useState<MoveResult | null>(null);
  const lost = !content && failure !== null;
  const move = (startEmpty: boolean) => () => {
    setMoved(null);
    void hub.change(async () => {
      const report = await moveLibrary(t.moveLibraryTitle, startEmpty);
      setMoved(report && report.result);
      return report && report.library;
    });
  };
  return (
    <section className="panel">
      <h2>{t.libraryHeading}</h2>
      <p>{t.libraryBody}</p>
      {content && <p className="path aside">{content.folder}</p>}
      <p role="status">{moved && t.libraryMoved[moved]}</p>
      {lost && <p>{t.startLibraryNote}</p>}
      <div className="actions">
        <button type="button" aria-disabled={hub.busy} onClick={move(false)}>
          {content ? t.moveLibrary : t.findLibrary}
        </button>
        {lost && (
          <button type="button" aria-disabled={hub.busy} onClick={move(true)}>
            {t.startLibrary}
          </button>
        )}
        {content && (
          <button type="button" onClick={() => void hub.network.ask(() => openFolder("library"))}>
            {t.openFolder}
          </button>
        )}
      </div>
    </section>
  );
}

interface ChoiceProps<Value extends string> {
  label: string;
  value: Value;
  options: Record<Value, string>;
  onChange: (value: Value) => void;
}

function Choice<Value extends string>({ label, value, options, onChange }: ChoiceProps<Value>) {
  return (
    <label className="setting">
      <span>{label}</span>
      <select
        value={value}
        onChange={(event) => {
          onChange(event.target.value as Value);
        }}
      >
        {(Object.keys(options) as Value[]).map((key) => (
          <option key={key} value={key}>
            {options[key]}
          </option>
        ))}
      </select>
    </label>
  );
}

interface SwitchProps {
  label: string;
  note?: ReactNode;
  on: boolean;
  onChange: (on: boolean) => void;
}

function Switch({ label, note, on, onChange }: SwitchProps) {
  return (
    <label className="setting">
      <span>
        {label}
        {note !== undefined && <span className="aside">{note}</span>}
      </span>
      <input
        type="checkbox"
        role="switch"
        className="switch"
        checked={on}
        onChange={(event) => {
          onChange(event.target.checked);
        }}
      />
    </label>
  );
}
