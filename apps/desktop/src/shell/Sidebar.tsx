import {
  ChevronsUpDown,
  Compass,
  Crown,
  Download,
  FolderOpen,
  Hammer,
  House,
  Library,
  RefreshCw,
  Settings,
  Users,
  type LucideIcon,
} from "lucide-react";
import { NETWORK_VIEWS, useHub, type View } from "../hub";
import { useText } from "../i18n";
import { openFolder, type Game, type Overview } from "../ipc";
import { Menu } from "../ui/Menu";
import { useArtwork } from "../ui/picture";
import { stateText } from "../views/stateText";
import { Logo } from "./Logo";

const VIEWS: [View, LucideIcon][] = [
  ["home", House],
  ["profiles", Library],
  ["explore", Compass],
  ["community", Users],
  ["create", Hammer],
  ["downloads", Download],
  ["settings", Settings],
];

export function Sidebar() {
  const { t } = useText();
  const { overview, route, go, network, preferences, hasNetwork } = useHub();
  const views = VIEWS.filter(
    ([view]) =>
      (hasNetwork || !NETWORK_VIEWS.includes(view)) &&
      (view !== "create" || preferences.createMods),
  );
  const pending = network.downloads?.length ?? 0;
  return (
    <header className="sidebar">
      <Logo />
      {overview && <GameMenu overview={overview} />}
      <nav aria-label={t.navigation}>
        {views.map(([view, Icon]) => {
          const current = view === route.view || (view === "profiles" && route.view === "profile");
          return (
            <button
              key={view}
              type="button"
              className={view === "downloads" ? "low" : undefined}
              title={t.views[view]}
              aria-current={current ? "page" : undefined}
              onClick={() => {
                go(view);
              }}
            >
              <Icon aria-hidden="true" />
              <span>{t.views[view]}</span>
              {view === "downloads" && pending > 0 && <span className="count new">{pending}</span>}
            </button>
          );
        })}
      </nav>
    </header>
  );
}

function GameMenu({ overview }: { overview: Overview }) {
  const { t } = useText();
  const { busy, check, go, network, selectGame } = useHub();
  const opening = overview.session === "starting" || overview.session === "running";
  const others = (Object.keys(t.games) as Game[]).filter((game) => game !== overview.game);
  const { title } = stateText(overview, t);
  return (
    <Menu
      label={`${t.games[overview.game]}. ${title}`}
      className="game-button"
      items={[
        ...others.map((game) => ({
          label: t.games[game],
          picture: <GameLogo game={game} />,
          disabled: busy || opening,
          onSelect: () => {
            selectGame(game);
          },
        })),
        null,
        { label: t.checkAgain, icon: RefreshCw, disabled: busy, onSelect: check },
        {
          label: t.openGameFolder,
          icon: FolderOpen,
          disabled: overview.location.folder === null,
          onSelect: () => void network.ask(() => openFolder("game")),
        },
        {
          label: t.gameSettings,
          icon: Settings,
          onSelect: () => {
            go("settings", "game");
          },
        },
      ]}
    >
      <GameLogo game={overview.game} />
      <span className="wide-only">
        <strong>{t.games[overview.game]}</strong>
        <small>{title}</small>
      </span>
      <ChevronsUpDown className="wide-only" aria-hidden="true" />
    </Menu>
  );
}

/** The real one, if this computer has it. */
function GameLogo({ game }: { game: Game }) {
  const logo = useArtwork("logo", game);
  return (
    <span className="game-logo">
      {logo ? <img src={logo} alt="" /> : logo === null && <Crown aria-hidden="true" />}
    </span>
  );
}
