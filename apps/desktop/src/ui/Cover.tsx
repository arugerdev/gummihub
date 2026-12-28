import { Crown, Puzzle, type LucideIcon } from "lucide-react";
import { useHub } from "../hub";
import type { Game } from "../ipc";
import { useArtwork } from "./picture";

/** The official pictures that a computer with the games has. GummiHub distributes none. */
export const ARTS = [
  "kh3",
  "khfm",
  "recom",
  "days",
  "kh2",
  "bbs",
  "recoded",
  "remix",
  "prologue",
  "khfm-pattern",
  "recom-pattern",
  "days-pattern",
  "kh2-pattern",
  "bbs-pattern",
  "recoded-pattern",
] as const;
export type Art = (typeof ARTS)[number];

const OF_GAME: Record<Game, Art> = {
  "kh3-steam": "kh3",
  "kh1-steam": "khfm",
  "recom-steam": "recom",
  "kh2-steam": "kh2",
  "bbs-steam": "bbs",
  "kh3d-steam": "prologue",
  "kh02-steam": "prologue",
};

export const artOf = (cover: string | null, game: Game) =>
  ARTS.find((art) => cover === `art:${art}`) ?? OF_GAME[game];

/** The picture that someone chose for a profile, or the one of the game. */
export function Cover({ cover }: { cover: string | null }) {
  const { game } = useHub();
  const own = cover?.startsWith("data:") ? cover : null;
  const art = useArtwork("cover", own === null ? artOf(cover, game) : null);
  const url = own ?? art;
  return url ? <img className="cover" src={url} alt="" /> : <Blank icon={Crown} />;
}

/** In place of a picture that does not exist or has not arrived. */
export function Blank({ icon: Icon = Puzzle }: { icon?: LucideIcon }) {
  return (
    <div className="cover blank" aria-hidden="true">
      <Icon />
    </div>
  );
}
