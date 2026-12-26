import {
  Bell,
  Camera,
  CircleUser,
  Cloud as CloudIcon,
  Compass,
  EllipsisVertical,
  Gavel,
  LogOut,
  Package,
  Trophy,
  Users,
} from "lucide-react";
import { useState } from "react";
import { connectCommunity, leaveCommunity } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { Menu } from "../../ui/Menu";
import { Tabs } from "../../ui/Tabs";
import { useMe } from "../../useCommunity";
import { Account } from "./Account";
import { Browse } from "./Browse";
import { Challenges } from "./Challenges";
import { Cloud } from "./Cloud";
import { News } from "./News";
import { People } from "./People";
import { Review } from "./Review";

type Tab =
  "packs" | "mods" | "captures" | "challenges" | "people" | "account" | "cloud" | "news" | "review";

export function Community() {
  const { t } = useText();
  const { server } = useHub().community;
  if (server === undefined) return <h1>{t.views.community}</h1>;
  return server === null ? <Connect /> : <Inside name={server.name} address={server.address} />;
}

const some = (count: number) => (count > 0 ? { count } : {});

function Connect() {
  const { t } = useText();
  const { network, community } = useHub();
  const [address, setAddress] = useState("");
  return (
    <>
      <h1>{t.views.community}</h1>
      <section className="panel">
        <p>{t.net.intro}</p>
        <p>{t.net.introServer}</p>
        <form
          className="name-form"
          onSubmit={(event) => {
            event.preventDefault();
            void network
              .ask(() => connectCommunity(address))
              .then((done) => {
                if (done) void community.reload();
              });
          }}
        >
          <label className="field">
            <span>{t.net.serverAddress}</span>
            <input
              required
              spellCheck={false}
              maxLength={300}
              value={address}
              onChange={(event) => {
                setAddress(event.target.value);
              }}
            />
          </label>
          <button type="submit" className="primary" aria-disabled={network.asking}>
            {network.asking ? t.connecting : t.net.connect}
          </button>
        </form>
        <p className="aside">{t.net.introPrivacy}</p>
      </section>
    </>
  );
}

function Inside({ name, address }: { name: string; address: string }) {
  const { t } = useText();
  const { route, go, network, community, cloud } = useHub();
  const { me } = useMe();
  const tabs: { id: Tab; label: string; icon: typeof Bell; count?: number }[] = [
    { id: "packs", label: t.net.tabs.packs, icon: Compass },
    { id: "mods", label: t.net.tabs.mods, icon: Package },
    { id: "captures", label: t.net.tabs.captures, icon: Camera },
    { id: "challenges", label: t.net.tabs.challenges, icon: Trophy },
    { id: "people", label: t.net.tabs.people, icon: Users },
    { id: "account", label: me ? t.net.tabs.account : t.net.signIn, icon: CircleUser },
  ];
  if (community.server?.signedIn) {
    const conflicts = cloud.view?.items.filter(({ standing }) => standing === "conflict") ?? [];
    tabs.push({
      id: "cloud",
      label: t.net.tabs.cloud,
      icon: CloudIcon,
      ...some(conflicts.length),
    });
  }
  if (me) tabs.push({ id: "news", label: t.net.tabs.news, icon: Bell, ...some(me.unseen) });
  if (me && me.role !== "member") {
    tabs.push({ id: "review", label: t.net.tabs.review, icon: Gavel, ...some(me.toReview) });
  }
  const tab = tabs.find(({ id }) => id === route.tab)?.id ?? "packs";
  return (
    <>
      <header className="heading">
        <div>
          <h1>{t.views.community}</h1>
          <p className="aside" title={address}>
            {name}
          </p>
        </div>
        <Menu
          label={t.actionOn(t.moreOptions, name)}
          items={[
            {
              label: t.net.leave,
              icon: LogOut,
              onSelect: () => {
                void network.ask(leaveCommunity).then((done) => {
                  if (done) void community.reload();
                });
              },
            },
          ]}
        >
          <EllipsisVertical aria-hidden="true" />
        </Menu>
      </header>
      <Tabs<Tab>
        label={t.views.community}
        tabs={tabs}
        value={tab}
        onChange={(next) => {
          go("community", next);
        }}
      >
        {tab === "packs" && <Browse key="packs" kind="pack" />}
        {tab === "mods" && <Browse key="mods" kind="mod" />}
        {tab === "captures" && <Browse key="captures" kind="capture" />}
        {tab === "challenges" && <Challenges />}
        {tab === "people" && <People />}
        {tab === "account" && <Account />}
        {tab === "cloud" && <Cloud />}
        {tab === "news" && <News />}
        {tab === "review" && <Review />}
      </Tabs>
    </>
  );
}
