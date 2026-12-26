import {
  Bell,
  Camera,
  CircleUser,
  Cloud as CloudIcon,
  Compass,
  Gavel,
  Trophy,
  Users,
} from "lucide-react";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { Tabs } from "../../ui/Tabs";
import { useMe } from "../../useCommunity";
import { Account } from "./Account";
import { Browse } from "./Browse";
import { Challenges } from "./Challenges";
import { Cloud } from "./Cloud";
import { NetworkOff } from "./NetworkOff";
import { News } from "./News";
import { People } from "./People";
import { Review } from "./Review";

type Tab = "packs" | "captures" | "challenges" | "people" | "account" | "cloud" | "news" | "review";

export function Community() {
  const { t } = useText();
  const { server } = useHub().community;
  return server ? (
    <Inside />
  ) : (
    <>
      <h1>{t.views.community}</h1>
      {server === null && <NetworkOff />}
    </>
  );
}

const some = (count: number) => (count > 0 ? { count } : {});

function Inside() {
  const { t } = useText();
  const { route, go, community, cloud } = useHub();
  const { me } = useMe();
  const tabs: { id: Tab; label: string; icon: typeof Bell; count?: number }[] = [
    { id: "packs", label: t.net.tabs.packs, icon: Compass },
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
      <h1>{t.views.community}</h1>
      <Tabs<Tab>
        label={t.views.community}
        tabs={tabs}
        value={tab}
        onChange={(next) => {
          go("community", next);
        }}
      >
        {tab === "packs" && <Browse key="packs" kind="pack" />}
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
