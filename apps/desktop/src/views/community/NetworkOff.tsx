import { switchNetwork } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";

/** In the place of what needs the network. */
export function NetworkOff() {
  const { t } = useText();
  const { network, community } = useHub();
  return (
    <div className="empty">
      <p>{t.networkOff}</p>
      <button
        type="button"
        className="primary"
        aria-disabled={network.asking}
        onClick={() => {
          void network.ask(async () => {
            await switchNetwork(true);
            await community.reload();
          });
        }}
      >
        {t.turnNetworkOn}
      </button>
    </div>
  );
}
