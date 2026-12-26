import { invoke } from "@tauri-apps/api/core";
import type { Comparison, Failure, Pack } from "./ipc";

// Mirrors crates/community, which is what the server and GummiHub say to each other.

export type Role = "member" | "reviewer" | "admin";
export type Kind = "pack" | "capture";
export type State = "pending" | "approved" | "rejected" | "withdrawn";
export type Order = "recent" | "rated" | "used";
export type Reason = "rights" | "harmful" | "abuse" | "personal" | "other";
export type Friendship = "none" | "asked" | "asking" | "friends";
export type Subject =
  | { kind: "publication"; code: string }
  | { kind: "comment"; id: number }
  | { kind: "person"; handle: string };

export interface PersonLine {
  handle: string;
  name: string;
}

export interface Item {
  code: string;
  kind: Kind;
  title: string;
  summary: string;
  author: PersonLine;
  image: number | null;
  mods: number;
  build: string | null;
  publishedAt: number;
  rating: number | null;
  ratings: number;
  users: number;
  favourites: number;
}

export interface PackMod {
  name: string;
  file: string;
  size: number;
  page: string | null;
  downloadable: boolean;
}

export interface Publication {
  item: Item;
  listed: boolean;
  notes: string;
  challenge: [number, string] | null;
  images: number[];
  mods: PackMod[];
  versions: {
    id: number;
    number: number;
    state: State;
    notes: string;
    reason: string | null;
    at: number;
  }[];
  comments: { id: number; author: PersonLine; body: string; at: number; mine: boolean }[];
  mine: boolean;
  favourite: boolean;
  uses: boolean;
  stars: number | null;
}

export interface Me {
  handle: string;
  name: string;
  bio: string;
  isPublic: boolean;
  role: Role;
  unseen: number;
  toReview: number;
  friends: PersonLine[];
  asking: PersonLine[];
  asked: PersonLine[];
  following: PersonLine[];
  blocked: PersonLine[];
  publications: {
    code: string;
    kind: Kind;
    listed: boolean;
    packId: string | null;
    /** From here on, of the last version. */
    version: number;
    title: string;
    summary: string;
    images: number[];
    number: number;
    state: State;
    reason: string | null;
    visible: boolean;
  }[];
}

export interface Person {
  handle: string;
  name: string;
  role: Role;
  about: {
    bio: string;
    since: number;
    challenges: number;
    users: number;
    favourites: Item[];
  } | null;
  followers: number;
  publications: Item[];
  following: boolean;
  friendship: Friendship;
  blocked: boolean;
  isMe: boolean;
  suspended: string | null;
}

export type News =
  | "approved"
  | "rejected"
  | "withdrawn"
  | "noLongerAvailable"
  | "published"
  | "commented"
  | "commentRemoved"
  | "followed"
  | "friendAsked"
  | "friendAccepted"
  | "reportUpheld"
  | "reportDismissed";

export interface Notification {
  id: number;
  news: News;
  actor: PersonLine | null;
  code: string | null;
  title: string | null;
  text: string;
  at: number;
  seen: boolean;
}

export interface Challenge {
  id: number;
  title: string;
  body: string;
  endsAt: number;
  open: boolean;
  captures: number;
  takenPart: boolean;
}

export interface Waiting {
  version: number;
  number: number;
  code: string;
  kind: Kind;
  title: string;
  summary: string;
  notes: string;
  author: PersonLine;
  at: number;
  images: number[];
  mods: PackMod[];
  challenge: [number, string] | null;
  listed: boolean;
  mine: boolean;
}

export interface ReportLine {
  id: number;
  subject: Subject;
  about: string;
  author: PersonLine;
  code: string | null;
  reporter: PersonLine;
  reason: Reason;
  body: string;
  at: number;
}

export interface RecordLine {
  id: number;
  actor: string;
  action: string;
  subject: string;
  note: string;
  at: number;
}

/** What each question answers with. */
export interface Answers {
  me: Me;
  page: { items: Item[]; more: boolean };
  publication: Publication;
  people: PersonLine[];
  person: Person;
  notifications: Notification[];
  challenges: Challenge[];
  queue: Waiting[];
  reports: ReportLine[];
  record: RecordLine[];
}

export type Question =
  | {
      do: "browse";
      captures?: boolean;
      words?: string;
      order?: Order;
      build?: string | null;
      challenge?: number | null;
      favourites?: boolean;
      following?: boolean;
      page?: number;
    }
  | { do: "me" | "notifications" | "challenges" | "queue" | "reports" | "record" }
  | { do: "publication"; code: string }
  | { do: "people"; words: string }
  | { do: "person"; handle: string };

export type Change =
  | { do: "editProfile"; name: string; bio: string; isPublic: boolean }
  | { do: "favourite" | "use"; code: string; on: boolean }
  | { do: "rate"; code: string; stars: number | null }
  | { do: "comment"; code: string; body: string }
  | { do: "removeComment"; id: number; reason: string }
  | { do: "withdraw"; code: string; version: number | null; reason: string }
  | { do: "report"; subject: Subject; reason: Reason; body: string }
  | { do: "follow" | "befriend" | "block"; handle: string; on: boolean }
  | { do: "createChallenge"; title: string; body: string; days: number }
  | { do: "closeChallenge"; id: number }
  | { do: "decide"; version: number; approve: boolean; reason: string }
  | { do: "resolve"; id: number; upheld: boolean; note: string }
  | { do: "suspend"; handle: string; reason: string | null }
  | { do: "setRole"; handle: string; role: Role };

export type Access =
  | { do: "register" | "signIn"; handle: string; password: string }
  | { do: "recover"; handle: string; key: string; password: string }
  | { do: "changePassword"; current: string; password: string }
  | { do: "signOut" }
  | { do: "erase"; password: string };

export interface Submission {
  title: string;
  summary: string;
  notes: string;
  listed: boolean;
  challenge: number | null;
  /** WebP in base64. */
  images: string[];
}

/** What the user keeps in the cloud. A revision is the one that was on screen. */
export type CloudDecision =
  | { do: "keep" | "stop" | "remove"; id: string }
  | { do: "useMine" | "useCloud"; id: string; revision: number }
  | { do: "keepBoth"; id: string; revision: number; name: string }
  | { do: "bring"; id: string; name: string };

export interface CloudItem {
  id: string;
  /** `null` for the settings, and for a profile that is only in the cloud. */
  profile: number | null;
  name: string;
  standing: "off" | "same" | "waiting" | "conflict" | "gone" | "onlyInCloud";
  cloud: { name: string; mods: number; revision: number; changedAt: number } | null;
  /** From this computer to the cloud. */
  comparison: Comparison | null;
  failure: Failure | null;
}

export interface CloudView {
  items: CloudItem[];
  failure: Failure | null;
  libraryChanged: boolean;
  settingsChanged: boolean;
}

export const syncCloud = (decision: CloudDecision | null, byItself: boolean) =>
  invoke<CloudView | null>("sync_cloud", { decision, byItself });
/** The name of the folder, or `null` if the user cancelled. */
export const exportAccount = (title: string) => invoke<string | null>("export_account", { title });

export interface CommunityServer {
  address: string;
  name: string;
  signedIn: boolean;
}

export const loadCommunity = () => invoke<CommunityServer | null>("load_community");
export const connectCommunity = (address: string) =>
  invoke<CommunityServer>("connect_community", { address });
export const leaveCommunity = () => invoke<null>("leave_community");
/** The recovery key, if there is a new one. */
export const communityAccess = (access: Access) =>
  invoke<string | null>("community_access", { access });
export const communityImage = (id: number) => invoke<ArrayBuffer>("community_image", { id });
export const publish = (profile: number | null, submission: Submission) =>
  invoke<string>("publish", { profile, submission });
export const openShared = (code: string) => invoke<Pack>("open_shared", { code });
export const changeCommunity = (call: Change) => invoke<unknown>("community_call", { call });

export async function askCommunity<Kind extends keyof Answers>(
  kind: Kind,
  call: Question,
): Promise<Answers[Kind]> {
  const reply = await invoke<{ kind: string; value: Answers[Kind] }>("community_call", { call });
  if (reply.kind !== kind) {
    // eslint-disable-next-line @typescript-eslint/only-throw-error
    throw { reason: "unexpectedAnswer", subject: null, detail: reply.kind };
  }
  return reply.value;
}
