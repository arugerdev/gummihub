import {
  CircleAlert,
  CircleArrowUp,
  CloudAlert,
  Download,
  FileQuestion,
  ShieldQuestion,
} from "lucide-react";
import { useHub } from "../hub";
import { useText } from "../i18n";
import type { MenuItem } from "../ui/Menu";

/** What is waiting for the user, each with the place where it is solved. */
export function useNotices(): MenuItem[] {
  const { t } = useText();
  const { overview, library, network, cloud, go, openProfile, hasNetwork } = useHub();
  const content = library.content;
  const list: MenuItem[] = [];
  const add = (label: string, icon: MenuItem["icon"], onSelect: () => void) => {
    list.push({ label, icon, onSelect });
  };
  if (overview?.play.kind === "interrupted") {
    add(t.recoveryTitle, CircleAlert, () => {
      go("home");
    });
  }
  const here = () => {
    go("profile");
  };
  if (content && content.problems.length > 0) add(t.problemsTitle, CircleAlert, here);
  for (const mod of content?.mods ?? []) {
    const version = mod.versions.find(({ id }) => id === mod.version);
    if (mod.enabled && version && !version.allowed) {
      add(t.notice.consent(mod.name), ShieldQuestion, here);
    }
  }
  for (const profile of content?.profiles ?? []) {
    if (profile.missing.length === 0) continue;
    add(t.notice.missing(profile.name, profile.missing.length), FileQuestion, () => {
      openProfile(profile.id);
    });
  }
  for (const item of (hasNetwork && cloud.view?.items) || []) {
    if (item.standing !== "conflict") continue;
    add(t.notice.conflict(item.name || t.net.cloudSettings), CloudAlert, () => {
      go("community", "cloud");
    });
  }
  const updates = network.explore?.updates.length ?? 0;
  if (updates > 0) add(t.notice.updates(updates), CircleArrowUp, here);
  const count = (stage: string) =>
    network.downloads?.filter((item) => item.stage === stage).length ?? 0;
  const downloads = () => {
    go("downloads");
  };
  if (count("failed") > 0) add(t.notice.failed(count("failed")), CircleAlert, downloads);
  if (count("ready") > 0) add(t.notice.ready(count("ready")), Download, downloads);
  return list;
}
