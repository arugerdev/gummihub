import { useEffect, useState } from "react";
import { useText } from "../i18n";
import {
  asFailure,
  compareProfiles,
  type CompareWith,
  type Comparison,
  type Failure,
} from "../ipc";
import { FailureText } from "./FailureText";
import { list as listOf } from "./format";

/** How to call what is only on one side. */
export interface Sides {
  onlyBefore: string;
  onlyAfter: string;
  before: string;
  after: string;
}

interface LoadedProps {
  profile: number;
  kind: CompareWith["kind"];
  id: number;
  sides: Sides;
}

/** Asks for the comparison. Give it a `key` so that another one starts from scratch. */
export function LoadedDifferences({ profile, kind, id, sides }: LoadedProps) {
  const { t } = useText();
  const [comparison, setComparison] = useState<Comparison | null>(null);
  const [failure, setFailure] = useState<Failure | null>(null);
  useEffect(() => {
    let current = true;
    compareProfiles(profile, { kind, id }).then(
      (result) => {
        if (current) setComparison(result);
      },
      (error: unknown) => {
        if (current) setFailure(asFailure(error));
      },
    );
    return () => {
      current = false;
    };
  }, [profile, kind, id]);
  return (
    <div role="status">
      {failure ? (
        <FailureText failure={failure} />
      ) : comparison ? (
        <Differences comparison={comparison} sides={sides} />
      ) : (
        <p className="aside">{t.comparing}</p>
      )}
    </div>
  );
}

export function Differences({ comparison, sides }: { comparison: Comparison; sides: Sides }) {
  const { t, language } = useText();
  const { onlyBefore, onlyAfter, changed, order } = comparison;
  if (onlyBefore.length + onlyAfter.length + changed.length === 0 && !order) {
    return <p>{t.noDifferences}</p>;
  }
  const list = (names: string[]) => listOf(names, language);
  return (
    <dl className="differences">
      {onlyAfter.length > 0 && (
        <div>
          <dt>{sides.onlyAfter}</dt>
          <dd>{list(onlyAfter)}</dd>
        </div>
      )}
      {onlyBefore.length > 0 && (
        <div>
          <dt>{sides.onlyBefore}</dt>
          <dd>{list(onlyBefore)}</dd>
        </div>
      )}
      {changed.length > 0 && (
        <div>
          <dt>{t.changedFile}</dt>
          {changed.map(({ name, before, after }, index) => (
            <dd key={index}>
              {name}:{" "}
              {before === after ? t.sameNameOtherContent(before) : t.fileChange(before, after)}
            </dd>
          ))}
        </div>
      )}
      {order && (
        <div>
          <dt>{t.otherOrder}</dt>
          <dd>{t.orderIn(sides.before, list(order.before))}</dd>
          <dd>{t.orderIn(sides.after, list(order.after))}</dd>
        </div>
      )}
    </dl>
  );
}
