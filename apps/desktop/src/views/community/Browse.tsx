import { Camera, PackagePlus, Search } from "lucide-react";
import { useEffect, useState } from "react";
import { askCommunity, type Item, type Kind, type Order } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { useAnswer } from "../../useCommunity";
import { ItemCard, Pending } from "./parts";

const TYPING_MS = 350;

interface Props {
  kind: Kind;
  /** Only those of a challenge. */
  challenge?: number;
}

export function Browse({ kind, challenge }: Props) {
  const captures = kind === "capture";
  const isPack = kind === "pack";
  const { t } = useText();
  const { network, community, show } = useHub();
  const [text, setText] = useState("");
  const [words, setWords] = useState("");
  const [order, setOrder] = useState<Order>("recent");
  const [mine, setMine] = useState<"" | "favourites" | "following">("");
  const [forMine, setForMine] = useState(false);
  const signedIn = community.server?.signedIn ?? false;
  const build = network.explore?.build ?? null;

  useEffect(() => {
    const timer = setTimeout(() => {
      setWords(text.trim());
    }, TYPING_MS);
    return () => {
      clearTimeout(timer);
    };
  }, [text]);

  const question = {
    do: "browse" as const,
    kind,
    words,
    order,
    build: forMine && isPack ? build : null,
    challenge: challenge ?? null,
    favourites: signedIn && mine === "favourites",
    following: signedIn && mine === "following",
  };
  const { value, failure } = useAnswer("page", question);
  const filtered = words !== "" || mine !== "" || forMine;

  return (
    <>
      {challenge === undefined && (
        <>
          {!captures && <CodeForm />}
          <div className="toolbar">
            <label className="grow with-icon">
              <span className="visually-hidden">{t.net.search}</span>
              <Search aria-hidden="true" />
              <input
                type="search"
                maxLength={100}
                placeholder={t.net.search}
                value={text}
                onChange={(event) => {
                  setText(event.target.value);
                }}
              />
            </label>
            {signedIn && (
              <label>
                <span className="visually-hidden">{t.net.whose}</span>
                <select
                  value={mine}
                  onChange={(event) => {
                    setMine(event.target.value as typeof mine);
                  }}
                >
                  <option value="">{t.net.everyone}</option>
                  <option value="following">{t.net.ofFollowed}</option>
                  <option value="favourites">{t.net.myFavourites}</option>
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
                <option value="recent">{t.newestFirst}</option>
                <option value="rated">{t.net.bestRated}</option>
                {isPack && <option value="used">{t.net.mostUsed}</option>}
              </select>
            </label>
            {kind === "mod" && signedIn && (
              <button
                type="button"
                className="primary"
                onClick={() => {
                  show({ kind: "sendMod", code: null });
                }}
              >
                <PackagePlus aria-hidden="true" />
                {t.net.sendMod}
              </button>
            )}
            {captures && signedIn && (
              <button
                type="button"
                className="primary"
                onClick={() => {
                  show({ kind: "capture", challenge: null });
                }}
              >
                <Camera aria-hidden="true" />
                {t.net.shareCapture}
              </button>
            )}
          </div>
          {isPack && build !== null && (
            <label className="choice">
              <input
                type="checkbox"
                checked={forMine}
                onChange={(event) => {
                  setForMine(event.target.checked);
                }}
              />
              {t.net.onlyMyVersion}
            </label>
          )}
        </>
      )}
      {!value ? (
        <Pending failure={failure} />
      ) : (
        <>
          <p role="status" className={value.items.length > 0 ? "visually-hidden" : "empty"}>
            {value.items.length > 0
              ? t.resultCount(value.items.length)
              : filtered
                ? t.net.nothingFound
                : { pack: t.net.noPacks, capture: t.net.noCaptures, mod: t.net.noMods }[kind]}
          </p>
          <Results
            key={`${JSON.stringify(question)} ${String(community.turn)}`}
            first={value.items}
            more={value.more}
            load={(page) => askCommunity("page", { ...question, page })}
          />
        </>
      )}
      {!captures && <p className="aside">{isPack ? t.net.packsNote : t.net.modsNote}</p>}
    </>
  );
}

interface ResultsProps {
  first: Item[];
  more: boolean;
  load: (page: number) => Promise<{ items: Item[]; more: boolean }>;
}

function Results({ first, more, load }: ResultsProps) {
  const { t } = useText();
  const { network } = useHub();
  const [rest, setRest] = useState<{ items: Item[]; more: boolean; page: number } | null>(null);
  const items = [...first, ...(rest?.items ?? [])];
  // Something may have been published in between.
  const known = new Set<string>();
  const shown = items.filter(({ code }) => !known.has(code) && known.add(code));
  return (
    <>
      <ul className="cards">
        {shown.map((item) => (
          <ItemCard key={item.code} item={item} />
        ))}
      </ul>
      {(rest?.more ?? more) && (
        <div className="actions">
          <button
            type="button"
            aria-disabled={network.asking}
            onClick={() => {
              void network.ask(async () => {
                const page = (rest?.page ?? 0) + 1;
                const next = await load(page);
                setRest({ items: [...(rest?.items ?? []), ...next.items], more: next.more, page });
              });
            }}
          >
            {t.showMore}
          </button>
        </div>
      )}
    </>
  );
}

function CodeForm() {
  const { t } = useText();
  const { show } = useHub();
  const [code, setCode] = useState("");
  return (
    <form
      className="fields code-form"
      onSubmit={(event) => {
        event.preventDefault();
        show({ kind: "publication", code });
      }}
    >
      <label>
        <span>{t.net.haveCode}</span>
        <input
          required
          spellCheck={false}
          maxLength={20}
          placeholder="ABCD-2345"
          value={code}
          onChange={(event) => {
            setCode(event.target.value);
          }}
        />
      </label>
      <button type="submit">{t.net.openCode}</button>
    </form>
  );
}
