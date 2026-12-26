import { Check, Download, RefreshCw } from "lucide-react";
import type { Item } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { installMod } from "../../ipc";
import { fileSize, list } from "../format";

/** Brings a mod of the network, or says where it is. */
export function InstallItem({ item }: { item: Item }) {
  const { t, language } = useText();
  const { network, library, go, show, say } = useHub();
  const { code, title, size } = item;
  const profile = library.content?.activeProfile;
  const queued = network.downloads?.find(
    ({ stage, origin }) =>
      stage !== "failed" && origin.provider === "gumminet" && origin.project === code,
  );
  const installed = network.explore?.installed.find((known) => known.code === code);
  const outdated = installed !== undefined && installed.number < item.number;
  if (queued) {
    return (
      <button
        type="button"
        onClick={() => {
          go("downloads");
        }}
      >
        {t.downloadStage[queued.stage]}
      </button>
    );
  }
  if (size === null || (installed && !outdated)) {
    return (
      <button
        type="button"
        aria-label={t.actionOn(installed ? t.packAvailable : t.seeSheet, title)}
        onClick={() => {
          show(installed ? { kind: "mod", id: installed.modId } : { kind: "publication", code });
        }}
      >
        {installed && <Check aria-hidden="true" />}
        {installed ? t.packAvailable : t.seeSheet}
      </button>
    );
  }
  const install = () => {
    if (profile === undefined || network.asking) return;
    void network.ask(async () => {
      const { byHand, off } = await installMod(profile, code);
      network.refresh();
      const notes = [
        ...(byHand.length > 0 ? [t.net.needsByHand(list(byHand, language))] : []),
        ...(off.length > 0 ? [t.net.needsOn(list(off, language))] : []),
      ];
      if (notes.length > 0) say(notes.join(" "));
    });
  };
  const label = outdated ? t.net.update : t.install;
  return (
    <button
      type="button"
      className="accent"
      aria-label={t.actionOn(label, title)}
      title={fileSize(size, language)}
      aria-disabled={profile === undefined || network.asking}
      onClick={install}
    >
      {outdated ? <RefreshCw aria-hidden="true" /> : <Download aria-hidden="true" />}
      {label}
    </button>
  );
}
