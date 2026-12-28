import {
  Compass,
  Download,
  ExternalLink,
  Link,
  Package,
  RefreshCw,
  Rss,
  Search,
  X,
} from "lucide-react";
import { useState } from "react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import {
  followLink,
  removeSource,
  searchGithub,
  type Entry,
  type FoundProject,
  type Origin,
} from "../ipc";
import { Blank, Cover } from "../ui/Cover";
import { LayoutToggle, useAsList } from "../ui/LayoutToggle";
import { Tabs } from "../ui/Tabs";
import { InstallButton, PageActions, isTested, mainRelease } from "./EntryDetail";
import { projectName } from "./Origin";
import { Browse } from "./community/Browse";
import { NetworkOff } from "./community/NetworkOff";
import { shortNumber } from "./format";

const TABS: Tab[] = ["network", "mods", "github", "sources"];
const PAGE = 24;
/** Only opened, because they do not let programs download without an agreement. */
const SITES = ["nexusmods", "gamebanana"] as const;
type Order = "popular" | "recent" | "name";
type Tab = "network" | "mods" | "github" | "sources";

export function Explore() {
  const { t } = useText();
  const { network, community, route, go, say, into, openProfile } = useHub();
  const { explore } = network;
  const { server } = community;
  const tab = TABS.find((id) => id === route.tab) ?? "network";
  const mods = server ? <Browse kind="mod" /> : server === null && <NetworkOff />;
  return (
    <>
      <header className="heading">
        <h1>{t.views.explore}</h1>
        {server && (
          <button
            type="button"
            aria-disabled={network.asking}
            onClick={() => {
              void network.checkSources().then((done) => {
                if (done) say(t.sourcesChecked);
              });
            }}
          >
            <RefreshCw aria-hidden="true" />
            {network.asking ? t.connecting : t.checkSources}
          </button>
        )}
      </header>
      {into && (
        <section className="filling">
          <Cover cover={into.cover} />
          <p>
            {t.addingTo} <strong>{into.name}</strong>
          </p>
          <button
            type="button"
            className="small"
            onClick={() => {
              openProfile(into.id);
            }}
          >
            {t.backToProfile}
          </button>
          <button
            type="button"
            className="icon-button plain"
            aria-label={t.stopAdding}
            title={t.stopAdding}
            onClick={() => {
              go("explore", route.tab);
            }}
          >
            <X aria-hidden="true" />
          </button>
        </section>
      )}
      {server?.team ? (
        <Tabs<Tab>
          label={t.views.explore}
          tabs={[
            { id: "network", label: t.theNetwork, icon: Compass },
            {
              id: "mods",
              label: t.fromSources,
              icon: Package,
              count: explore?.entries.length ?? 0,
            },
            { id: "github", label: t.searchGithub, icon: Search },
            { id: "sources", label: t.sources, icon: Rss, count: explore?.sources.length ?? 0 },
          ]}
          value={tab}
          onChange={(next) => {
            go("explore", next, route.into);
          }}
        >
          {tab !== "network" && <p className="aside">{t.onlyTheTeam}</p>}
          {tab === "network" && mods}
          {tab === "mods" && <Offer />}
          {tab === "github" && <GithubSearch />}
          {tab === "sources" && <Sources />}
        </Tabs>
      ) : (
        mods
      )}
    </>
  );
}

/** What the sources of the user have. */
function Offer() {
  const { t, language } = useText();
  const { network, go } = useHub();
  const [search, setSearch] = useState("");
  const [category, setCategory] = useState("");
  const [source, setSource] = useState("");
  const [tested, setTested] = useState(false);
  const [order, setOrder] = useState<Order>("popular");
  const [limit, setLimit] = useState(PAGE);
  const [asList, setAsList] = useAsList("sources-as-list");

  const { explore } = network;
  if (!explore) return null;
  const { entries, sources, build } = explore;
  if (entries.length === 0) {
    return (
      <div className="empty">
        <p>{t.exploreEmpty}</p>
        <div className="actions">
          <button
            type="button"
            className="primary"
            onClick={() => {
              go("explore", "github");
            }}
          >
            {t.searchGithub}
          </button>
          <button
            type="button"
            onClick={() => {
              go("explore", "sources");
            }}
          >
            {t.addSource}
          </button>
        </div>
      </div>
    );
  }

  const categories = [...new Set(entries.flatMap((entry) => entry.category ?? []))].sort((a, b) =>
    a.localeCompare(b, language),
  );
  const knowsVersions =
    build !== null &&
    entries.some((entry) => entry.releases.some((release) => release.testedOn.length > 0));
  // A filter whose control is gone would hide mods without anyone knowing why.
  const byCategory = categories.includes(category) ? category : "";
  const bySource = sources.length > 1 ? source : "";
  const byVersion = knowsVersions && tested;

  const words = search.trim().toLocaleLowerCase(language).split(/\s+/).filter(Boolean);
  const newest = (entry: Entry) => entry.releases[0]?.date ?? "";
  const shown = entries
    .filter((entry) => {
      const { name, author, summary, project, releases } = entry;
      const text = [name, author, summary, project, ...releases.map((release) => release.tag)]
        .join(" ")
        .toLocaleLowerCase(language);
      return (
        words.every((word) => text.includes(word)) &&
        (byCategory === "" || entry.category === byCategory) &&
        (bySource === "" || String(entry.source) === bySource) &&
        (!byVersion || releases.some((release) => isTested(release, build)))
      );
    })
    .sort((a, b) => {
      const first =
        order === "popular"
          ? (b.downloads ?? -1) - (a.downloads ?? -1)
          : order === "recent"
            ? newest(b).localeCompare(newest(a))
            : 0;
      return first || a.name.localeCompare(b.name, language);
    });

  return (
    <>
      <div className="toolbar">
        <label className="grow with-icon">
          <span className="visually-hidden">{t.searchMods}</span>
          <Search aria-hidden="true" />
          <input
            type="search"
            placeholder={t.searchMods}
            value={search}
            onChange={(event) => {
              setSearch(event.target.value);
              setLimit(PAGE);
            }}
          />
        </label>
        {categories.length > 0 && (
          <label>
            <span className="visually-hidden">{t.category}</span>
            <select
              value={byCategory}
              onChange={(event) => {
                setCategory(event.target.value);
              }}
            >
              <option value="">{t.anyCategory}</option>
              {categories.map((name) => (
                <option key={name}>{name}</option>
              ))}
            </select>
          </label>
        )}
        {sources.length > 1 && (
          <label>
            <span className="visually-hidden">{t.source}</span>
            <select
              value={bySource}
              onChange={(event) => {
                setSource(event.target.value);
              }}
            >
              <option value="">{t.anySource}</option>
              {sources.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.name}
                </option>
              ))}
            </select>
          </label>
        )}
        <label>
          <span className="visually-hidden">{t.sortBy}</span>
          <select
            value={order}
            onChange={(event) => {
              setOrder(event.target.value as Order);
            }}
          >
            <option value="popular">{t.mostDownloaded}</option>
            <option value="recent">{t.newestFirst}</option>
            <option value="name">{t.byName}</option>
          </select>
        </label>
        <LayoutToggle asList={asList} onChange={setAsList} />
      </div>
      {knowsVersions && (
        <label className="choice">
          <input
            type="checkbox"
            checked={tested}
            onChange={(event) => {
              setTested(event.target.checked);
            }}
          />
          {t.onlyTested}
        </label>
      )}
      <p role="status" className={shown.length > 0 ? "visually-hidden" : "empty"}>
        {shown.length > 0 ? t.resultCount(shown.length) : t.nothingFound}
      </p>
      <ul className={asList ? "cards list" : "cards"}>
        {shown.slice(0, limit).map((entry) => (
          <EntryCard key={`${String(entry.source)} ${entry.project}`} entry={entry} />
        ))}
      </ul>
      {shown.length > limit && (
        <div className="actions">
          <button
            type="button"
            onClick={() => {
              setLimit(limit + PAGE);
            }}
          >
            {t.showMore}
          </button>
        </div>
      )}
      <p className="aside">{t.exploreBody}</p>
    </>
  );
}

function EntryCard({ entry }: { entry: Entry }) {
  const { t, language } = useText();
  const { show } = useHub();
  const release = mainRelease(entry);
  return (
    <li className="card item">
      <Blank />
      <div className="card-text">
        <h2 title={entry.name}>
          <button
            type="button"
            className="card-open"
            onClick={() => {
              show({ kind: "entry", provider: entry.provider, project: entry.project });
            }}
          >
            {entry.name}
          </button>
        </h2>
        <p className="aside one-line">{t.by(entry.author)}</p>
        <p className="aside summary">{entry.summary}</p>
      </div>
      <p className="aside facts-line">
        {release && <span className="one-line">{release.tag}</span>}
        {entry.category !== null && <span className="one-line">{entry.category}</span>}
        {entry.downloads !== null && (
          <span className="rating" title={t.downloadsOf(entry.downloads)}>
            <Download aria-hidden="true" />
            <span className="visually-hidden">{t.downloadsOf(entry.downloads)}</span>
            <span aria-hidden="true">{shortNumber(entry.downloads, language)}</span>
          </span>
        )}
      </p>
      <div className="card-actions">
        <InstallButton entry={entry} />
      </div>
    </li>
  );
}

function GithubSearch() {
  const { t } = useText();
  const { network, say, go, show } = useHub();
  const [search, setSearch] = useState("");
  const [found, setFound] = useState<{ words: string; projects: FoundProject[] } | null>(null);
  const known = (project: string) =>
    network.explore?.sources.some(
      (item) => item.provider === "github" && item.project.toLowerCase() === project.toLowerCase(),
    ) ?? false;
  return (
    <>
      <form
        className="toolbar"
        onSubmit={(event) => {
          event.preventDefault();
          void network.ask(async () => {
            const projects = await searchGithub(search);
            setFound({ words: search.trim(), projects });
          });
        }}
      >
        <label className="grow with-icon">
          <span className="visually-hidden">{t.searchGithub}</span>
          <Search aria-hidden="true" />
          <input
            type="search"
            placeholder={t.githubHint}
            value={search}
            onChange={(event) => {
              setSearch(event.target.value);
            }}
          />
        </label>
        <button type="submit" className="primary" aria-disabled={network.asking}>
          {network.asking ? t.connecting : t.search}
        </button>
      </form>
      <p role="status" className="aside">
        {found
          ? found.projects.length === 0
            ? t.githubNothing
            : t.githubResults(found.words, found.projects.length)
          : t.githubResultsBody}
      </p>
      {found && found.projects.length > 0 && (
        <ul className="rows">
          {found.projects.map((item) => {
            const added = known(item.project);
            const see = () => {
              go("explore");
              show({ kind: "entry", provider: "github", project: item.project });
            };
            return (
              <li key={item.project} className="row">
                <div className="row-main">
                  <h3>{item.name}</h3>
                  <p className="aside">{t.by(item.author)}</p>
                  {item.summary !== "" && <p>{item.summary}</p>}
                </div>
                <div className="actions">
                  <button
                    type="button"
                    className="small"
                    aria-label={t.actionOn(t.openPage, item.name)}
                    onClick={() => {
                      network.open("github", item.project);
                    }}
                  >
                    <ExternalLink aria-hidden="true" />
                    {t.openPage}
                  </button>
                  <button
                    type="button"
                    className="small accent"
                    aria-label={t.actionOn(t.seeDownloads, item.name)}
                    aria-disabled={network.asking}
                    onClick={() => {
                      if (added) {
                        see();
                        return;
                      }
                      void network
                        .ask(async () => {
                          const result = await followLink(`https://github.com/${item.project}`);
                          if (result.kind === "page") return;
                          network.setExplore(result.explore);
                          say(t.sourceAdded(result.name));
                        })
                        .then((done) => {
                          if (done) see();
                        });
                    }}
                  >
                    {t.seeDownloads}
                  </button>
                </div>
              </li>
            );
          })}
        </ul>
      )}
    </>
  );
}

function Sources() {
  const { t, language } = useText();
  const { network, say } = useHub();
  const [link, setLink] = useState("");
  const [page, setPage] = useState<Origin | null>(null);
  const sources = network.explore?.sources ?? [];
  return (
    <>
      <form
        className="toolbar"
        onSubmit={(event) => {
          event.preventDefault();
          if (link.trim() === "") return;
          void network.ask(async () => {
            setPage(null);
            const result = await followLink(link);
            if (result.kind === "page") {
              setPage(result.origin);
            } else {
              network.setExplore(result.explore);
              say(t.sourceAdded(result.name));
            }
            setLink("");
          });
        }}
      >
        <label className="grow field">
          <span>{t.pasteLink}</span>
          <input
            type="text"
            inputMode="url"
            spellCheck={false}
            placeholder="https://github.com/…"
            value={link}
            onChange={(event) => {
              setLink(event.target.value);
            }}
          />
        </label>
        <button
          type="submit"
          className="primary"
          aria-disabled={network.asking || link.trim() === ""}
        >
          <Link aria-hidden="true" />
          {network.asking ? t.connecting : t.addLink}
        </button>
      </form>
      {page && (
        <section className="notice calm" role="status">
          <h2>{t.pageTitle(t.provider[page.provider])}</h2>
          <p>{t.pageBody}</p>
          <p className="path aside">{page.page}</p>
          <PageActions entry={page} />
        </section>
      )}
      {sources.length === 0 ? (
        <p className="empty">{t.noSources}</p>
      ) : (
        <ul className="rows">
          {sources.map((item) => (
            <li key={item.id} className="row">
              <div className="row-main">
                <h3>{item.name}</h3>
                <p className="aside path">
                  {t.provider[item.provider]}, {projectName(item)}
                </p>
                <p className="aside">
                  {t.checkedOn(new Date(item.checkedAt * 1000).toLocaleString(language))}
                </p>
              </div>
              <button
                type="button"
                className="small"
                aria-label={t.actionOn(t.removeSource, item.name)}
                aria-disabled={network.asking}
                onClick={() => {
                  void network.ask(async () => {
                    network.setExplore(await removeSource(item.id));
                  });
                }}
              >
                {t.removeSource}
              </button>
            </li>
          ))}
        </ul>
      )}
      <section className="panel">
        <h2>{t.otherSites}</h2>
        <p>{t.otherSitesBody}</p>
        <div className="actions">
          {SITES.map((site) => (
            <button
              key={site}
              type="button"
              onClick={() => {
                network.open(site, null);
              }}
            >
              <ExternalLink aria-hidden="true" />
              {t.browse(t.provider[site])}
            </button>
          ))}
        </div>
      </section>
    </>
  );
}
