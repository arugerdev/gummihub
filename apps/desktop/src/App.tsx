import { X } from "lucide-react";
import { useEffect, useState } from "react";
import { TechnicalDetail } from "./TechnicalDetail";
import { HubProvider, useHubState } from "./hub";
import { LanguageContext, messages } from "./i18n";
import { SearchPalette } from "./shell/SearchPalette";
import { Sidebar } from "./shell/Sidebar";
import { TopBar } from "./shell/TopBar";
import { Alerts } from "./views/Alerts";
import { Community } from "./views/community/Community";
import { Create } from "./views/Create";
import { Details } from "./views/Details";
import { Downloads } from "./views/Downloads";
import { Explore } from "./views/Explore";
import { Home } from "./views/Home";
import { PlayQuestion } from "./views/PlayQuestion";
import { ProfilePage } from "./views/ProfilePage";
import { Profiles } from "./views/Profiles";
import { Settings } from "./views/Settings";

export function App() {
  const hub = useHubState();
  const [searching, setSearching] = useState(false);
  const { overview, failure, language, route, toast } = hub;
  const t = messages[language];
  const { view } = route;

  useEffect(() => {
    const listen = (event: KeyboardEvent) => {
      if (event.ctrlKey && !event.altKey && event.key.toLowerCase() === "k") {
        event.preventDefault();
        // What is open has to be answered or closed first.
        if (!document.querySelector("dialog[open]")) setSearching(true);
      }
    };
    window.addEventListener("keydown", listen);
    return () => {
      window.removeEventListener("keydown", listen);
    };
  }, []);

  return (
    <LanguageContext value={language}>
      <HubProvider value={hub}>
        <div className="shell">
          <Sidebar />
          <TopBar
            onSearch={() => {
              setSearching(true);
            }}
          />
          <main
            key={`${overview?.game ?? ""}-${view}`}
            className={view === "home" && overview ? "home" : undefined}
            hidden={view === "create" && overview !== null}
          >
            {overview ? (
              <>
                {view !== "home" && view !== "create" && <Alerts />}
                {view === "home" && <Home overview={overview} />}
                {view === "profiles" && <Profiles />}
                {view === "profile" && <ProfilePage />}
                {view === "explore" && <Explore />}
                {view === "community" && <Community />}
                {view === "downloads" && <Downloads />}
                {view === "settings" && <Settings overview={overview} />}
              </>
            ) : failure === null ? (
              <p role="status">{t.loading}</p>
            ) : (
              <section className="notice" role="alert">
                <h1>{t.fatalTitle}</h1>
                <p>{t.fatalBody}</p>
                <TechnicalDetail label={t.technicalDetail} text={failure} />
                <button type="button" aria-disabled={hub.busy} onClick={hub.check}>
                  {t.retry}
                </button>
              </section>
            )}
          </main>
          {/* It stays while another view is shown, so nothing typed or running is lost. */}
          {overview && hub.hasNetwork && hub.preferences.createMods && (
            <main hidden={view !== "create"}>
              {view === "create" && <Alerts />}
              <Create visible={view === "create"} />
            </main>
          )}
        </div>
        {searching && (
          <SearchPalette
            onClose={() => {
              setSearching(false);
            }}
          />
        )}
        <Details />
        <PlayQuestion />
        <div className="toast" role="status">
          {toast !== null && (
            <>
              <p>{toast}</p>
              <button
                type="button"
                className="icon-button plain"
                aria-label={t.close}
                onClick={() => {
                  hub.say(null);
                }}
              >
                <X aria-hidden="true" />
              </button>
            </>
          )}
        </div>
      </HubProvider>
    </LanguageContext>
  );
}
