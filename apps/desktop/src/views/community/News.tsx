import type { Notification } from "../../community";
import { useHub } from "../../hub";
import { useText } from "../../i18n";
import { useAnswer } from "../../useCommunity";
import { dayAndTime } from "../format";
import { Pending } from "./parts";

export function News() {
  const { t, language } = useText();
  const { show } = useHub();
  const { value, failure } = useAnswer("notifications", { do: "notifications" });
  if (!value) return <Pending failure={failure} />;
  if (value.length === 0) return <p className="empty">{t.net.noNews}</p>;
  const open = ({ news, code, actor }: Notification) => {
    // Its author finds what was refused among their publications.
    if (code !== null && !["rejected", "withdrawn", "noLongerAvailable"].includes(news)) {
      return { kind: "publication" as const, code };
    }
    return code === null && actor ? { kind: "person" as const, handle: actor.handle } : null;
  };
  return (
    <ul className="rows">
      {value.map((item) => {
        const target = open(item);
        const text = t.net.news[item.news](item.actor?.name ?? "", item.title ?? "", item.text);
        return (
          <li key={item.id}>
            <p className="spread">
              {target ? (
                <button
                  type="button"
                  className="link"
                  onClick={() => {
                    show(target);
                  }}
                >
                  {text}
                </button>
              ) : (
                <span>{text}</span>
              )}
              <span className="aside">
                {!item.seen && <span className="badge good">{t.net.isNew}</span>}{" "}
                {dayAndTime(item.at, language)}
              </span>
            </p>
          </li>
        );
      })}
    </ul>
  );
}
