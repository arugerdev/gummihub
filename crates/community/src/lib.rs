//! What GummiHub and its community server say to each other. Described in `docs/gumminet.md`.

use gummi_contents::Limits;
pub use gummi_contents::{Report, Sign};
use serde::{Deserialize, Serialize};

pub const MAX_IMAGES: usize = 4;
pub const MAX_IMAGE_BYTES: usize = 700 * 1024;
pub const PAGE: usize = 24;
/// Of the file of a mod.
pub const MAX_MOD_BYTES: u64 = 200 * MIB;
/// While none of theirs has been approved.
pub const MAX_FIRST_MOD_BYTES: u64 = 50 * MIB;
pub const MAX_NEEDS: usize = 20;
/// The server unpacks each PAK in a place that is not large.
pub const LIMITS: Limits = Limits {
    unpacked: 1024 * MIB,
    pak: 250 * MIB,
};
const MIB: u64 = 1024 * 1024;
/// Without the ones that look like others.
pub const CODE_LETTERS: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
const CODE_LENGTH: usize = 8;

/// The code of a publication as `ABCD-EFGH`, however it was typed.
pub fn read_code(text: &str) -> Option<String> {
    let letters: String = text
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let valid = letters.bytes().all(|byte| CODE_LETTERS.contains(&byte));
    (letters.len() == CODE_LENGTH && valid).then(|| format!("{}-{}", &letters[..4], &letters[4..]))
}

/// The name that identifies an account. Short and without letters that imitate others.
pub fn is_handle(text: &str) -> bool {
    let edge = |byte: Option<&u8>| byte.is_some_and(u8::is_ascii_alphanumeric);
    (3..=20).contains(&text.len())
        && edge(text.as_bytes().first())
        && edge(text.as_bytes().last())
        && text
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    Member,
    /// Decides what is published and answers reports.
    Reviewer,
    /// Also gives roles and reads the record of decisions.
    Admin,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// A shared profile.
    #[default]
    Pack,
    /// A picture of the game, on its own or for a challenge.
    Capture,
    Mod,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    /// Its file has not arrived, or has not been checked. Nobody reviews it yet.
    Uploading,
    Pending,
    Approved,
    Rejected,
    Withdrawn,
}

/// Why the file of a mod can be given to others.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Permission {
    /// Whoever sends it made it.
    Own,
    /// Its author allows it, and the note says where.
    Granted,
    /// It is not known that it can: there is only an address, and no file.
    LinkOnly,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Order {
    #[default]
    Recent,
    Rated,
    Used,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    Rights,
    Harmful,
    Abuse,
    Personal,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Subject {
    Publication { code: String },
    Comment { id: i64 },
    Person { handle: String },
}

/// `POST /v1/account`. What has to do with a password or a session.
#[derive(Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum Access {
    Register {
        handle: String,
        password: String,
    },
    SignIn {
        handle: String,
        password: String,
        /// Of the second factor, if the account has one.
        #[serde(default)]
        code: Option<String>,
    },
    /// With the key that was given when registering. Gives another one and turns off the second
    /// factor, unless they have a role.
    Recover {
        handle: String,
        key: String,
        password: String,
    },
    ChangePassword {
        current: String,
        password: String,
    },
    /// Gives what an authenticator needs. It is not asked for until it is confirmed.
    BeginSecondFactor {
        password: String,
    },
    ConfirmSecondFactor {
        code: String,
    },
    EndSecondFactor {
        password: String,
        code: String,
    },
    SignOut,
    /// Deletes the account and all that is theirs. Answers without a session.
    Erase {
        password: String,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub token: String,
    /// Only when it is new. The server does not keep it as it is.
    pub recovery_key: Option<String>,
    /// The secret of a second factor that has just begun, as authenticators read it.
    pub authenticator: Option<String>,
}

/// `POST /v1/publish`. It is not shown to anyone else until a reviewer approves it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Submission {
    pub title: String,
    pub summary: String,
    /// What changes in this version.
    pub notes: String,
    /// False if only who has the code should find it.
    pub listed: bool,
    /// The GummiPack. Without it or a sheet, it is a capture.
    #[serde(default)]
    pub pack: Option<String>,
    #[serde(default)]
    pub sheet: Option<ModSheet>,
    /// The mod of theirs that it is another version of.
    #[serde(default)]
    pub code: Option<String>,
    pub challenge: Option<i64>,
    /// By its code. Without one, that of the pack or Kingdom Hearts III.
    #[serde(default)]
    pub game: Option<String>,
    /// WebP in base64.
    pub images: Vec<String>,
}

/// What whoever sends a mod says about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModSheet {
    /// How its author calls this version. If the file says it, that is the one.
    pub version: String,
    /// Who made it, and what it is based on.
    pub authors: String,
    pub permission: Permission,
    pub permission_note: String,
    /// Where it is from. Needed if there is no file.
    pub page: Option<String>,
    /// Other mods of the network, by their code, or anything else by its name.
    pub needs: Vec<String>,
    pub file: Option<ModFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModFile {
    pub name: String,
    pub size: u64,
    /// In hexadecimal. The file that arrives, and the one that others get, has to be this one.
    pub sha256: String,
}

/// What publishing answers with.
#[derive(Debug, Serialize, Deserialize)]
pub struct Sent {
    pub code: String,
    /// It is not sent to review until its file is.
    pub upload: Option<Upload>,
}

/// `PUT` the file to `address`, and then `POST /v1/files/{version}` so that it is checked.
#[derive(Debug, Serialize, Deserialize)]
pub struct Upload {
    pub version: i64,
    /// It stops working soon. Without it, to `/v1/files/{version}` of the server.
    pub address: Option<String>,
}

/// `POST /v1/call`. Everything else.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum Call {
    Me,
    /// To play together: says which Steam account is theirs and gets the ones of their friends.
    /// Nobody else can ask for it.
    Meet {
        /// As a text: JavaScript does not keep a number that long.
        steam: String,
    },
    #[serde(rename_all = "camelCase")]
    EditProfile {
        name: String,
        bio: String,
        /// Anyone can see the page. Otherwise, only friends.
        is_public: bool,
    },
    Browse(Browse),
    Publication {
        code: String,
    },
    Favourite {
        code: String,
        on: bool,
    },
    /// A voluntary statistic: the person says that they use it.
    Use {
        code: String,
        on: bool,
    },
    Rate {
        code: String,
        /// `None` takes it back.
        stars: Option<u8>,
    },
    Comment {
        code: String,
        body: String,
    },
    /// By its author, or by a reviewer with a reason.
    RemoveComment {
        id: i64,
        reason: String,
    },
    Withdraw {
        code: String,
        /// `None` withdraws them all.
        version: Option<i64>,
        reason: String,
        /// It is harmful: GummiHub warns whoever has it. Only for reviewers, and also about
        /// what its author had already withdrawn.
        #[serde(default)]
        urgent: bool,
    },
    /// What was withdrawn for being harmful. All of it, so that nobody says what they have.
    Recalls,
    /// What it takes to install a mod: the last version, or the one with that number.
    Release {
        code: String,
        #[serde(default)]
        number: Option<i64>,
    },
    /// The last one of each mod that anyone can find, for the same reason as `Recalls`.
    Releases,
    Report {
        subject: Subject,
        reason: Reason,
        body: String,
    },
    People {
        words: String,
    },
    Person {
        handle: String,
    },
    Follow {
        handle: String,
        on: bool,
    },
    /// Asks for it or accepts it. Without `on`, declines it or ends it.
    Befriend {
        handle: String,
        on: bool,
    },
    Block {
        handle: String,
        on: bool,
    },
    Notifications,
    Challenges,
    CreateChallenge {
        title: String,
        body: String,
        days: u32,
    },
    CloseChallenge {
        id: i64,
    },
    /// What waits for a reviewer.
    Queue,
    Decide {
        version: i64,
        approve: bool,
        reason: String,
        /// Whoever approves a mod says that they have scanned it and tried it.
        #[serde(default)]
        checked: bool,
    },
    Reports,
    Resolve {
        id: i64,
        upheld: bool,
        note: String,
    },
    /// Without a reason, lifts it.
    Suspend {
        handle: String,
        reason: Option<String>,
    },
    SetRole {
        handle: String,
        role: Role,
    },
    /// Whether they can send mods with code. Only for administrators.
    Trust {
        handle: String,
        on: bool,
    },
    /// It was not harmful after all.
    EndRecall {
        code: String,
    },
    Record,
    /// What they keep in the cloud.
    Cloud,
    /// What the computers have is not touched.
    CloudRemove {
        id: String,
    },
    /// All that is kept about them.
    Export,
}

/// `POST /v1/cloud`. Answers with its `CloudLine`.
#[derive(Debug, Serialize, Deserialize)]
pub struct CloudChange {
    /// The revision that this one follows, or nothing if it is the first.
    pub after: Option<i64>,
    pub content: CloudContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "text", rename_all = "camelCase")]
pub enum CloudContent {
    /// A GummiPack.
    Profile(String),
    /// How GummiHub looks and behaves, as a JSON object that only GummiHub understands.
    Settings(String),
}

/// The settings are kept as one more, with this identifier.
pub const SETTINGS_ID: &str = "settings";
pub const MAX_SETTINGS_BYTES: usize = 4096;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloudLine {
    /// That of its GummiPack, which is the same on every computer, or `SETTINGS_ID`.
    pub id: String,
    pub name: String,
    pub mods: u32,
    /// Another one with each change, at random: it only serves to know if it is the same.
    pub revision: i64,
    pub changed_at: i64,
}

/// `GET /v1/cloud/{id}`.
#[derive(Debug, Serialize, Deserialize)]
pub struct CloudItem {
    pub line: CloudLine,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Browse {
    pub kind: Kind,
    /// By its code. Without one, Kingdom Hearts III.
    pub game: Option<String>,
    pub words: String,
    pub order: Order,
    /// Made with this version of the game.
    pub build: Option<String>,
    pub author: Option<String>,
    pub challenge: Option<i64>,
    pub favourites: bool,
    /// By whom the person follows.
    pub following: bool,
    pub page: u32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum Reply {
    Done,
    Me(Me),
    Friends(Vec<Friend>),
    Page(Page),
    Publication(Box<Publication>),
    People(Vec<PersonLine>),
    Person(Box<Person>),
    Notifications(Vec<Notification>),
    Challenges(Vec<Challenge>),
    Queue(Vec<Waiting>),
    Reports(Vec<ReportLine>),
    Record(Vec<RecordLine>),
    Recalls(Vec<Recall>),
    Release(Box<Release>),
    Releases(Vec<Release>),
    Cloud(Vec<CloudLine>),
    Export(serde_json::Value),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    pub handle: String,
    pub name: String,
    pub bio: String,
    pub is_public: bool,
    pub role: Role,
    pub second_factor: bool,
    /// Their role allows nothing until they sign in with a second factor.
    pub locked: bool,
    /// Can send mods with code.
    pub trusted: bool,
    pub unseen: u32,
    /// What waits for them if they review.
    pub to_review: u32,
    pub friends: Vec<PersonLine>,
    pub asking: Vec<PersonLine>,
    pub asked: Vec<PersonLine>,
    pub following: Vec<PersonLine>,
    pub blocked: Vec<PersonLine>,
    pub publications: Vec<Mine>,
}

/// One of their own, in whatever state it is.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mine {
    pub code: String,
    pub kind: Kind,
    pub listed: bool,
    pub pack_id: Option<String>,
    /// From here on, of the last version.
    pub version: i64,
    pub title: String,
    pub summary: String,
    pub images: Vec<i64>,
    pub number: i64,
    pub state: State,
    pub reason: Option<String>,
    /// There is a version that others can see.
    pub visible: bool,
    pub sheet: Option<Sheet>,
}

/// What there is to know about a version of a mod.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sheet {
    pub version: String,
    pub authors: String,
    pub permission: Permission,
    pub permission_note: String,
    pub page: Option<String>,
    pub needs: Vec<Need>,
    pub file: Option<ModFile>,
    /// What the server saw in the file.
    pub report: Option<Report>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Need {
    pub name: String,
    /// If it is in the network.
    pub code: Option<String>,
}

/// Someone to play with.
#[derive(Debug, Serialize, Deserialize)]
pub struct Friend {
    pub handle: String,
    pub name: String,
    /// Without one, they have not played with friends for a while.
    pub steam: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PersonLine {
    pub handle: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Page {
    pub items: Vec<Item>,
    pub more: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub code: String,
    pub kind: Kind,
    pub title: String,
    pub summary: String,
    pub author: PersonLine,
    pub image: Option<i64>,
    pub mods: u32,
    pub build: Option<String>,
    pub published_at: i64,
    pub rating: Option<f64>,
    pub ratings: u32,
    pub users: u32,
    pub favourites: u32,
    /// Of its last version, as the network counts them.
    pub number: i64,
    /// How the author of a mod calls that version.
    pub label: Option<String>,
    /// Of the file of a mod. Without it, it is only a link.
    pub size: Option<u64>,
}

/// A version of a mod that anyone can have.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub code: String,
    pub number: i64,
    /// Its file is at `GET /v1/files/{version}`.
    pub version: i64,
    pub label: String,
    pub title: String,
    pub author: String,
    pub at: i64,
    pub file: Option<ModFile>,
    /// How many mods there are in the file.
    pub mods: u32,
    pub needs: Vec<Need>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Publication {
    pub item: Item,
    pub listed: bool,
    pub notes: String,
    pub challenge: Option<(i64, String)>,
    pub images: Vec<i64>,
    pub mods: Vec<PackMod>,
    pub sheet: Option<Sheet>,
    pub versions: Vec<VersionLine>,
    pub comments: Vec<Comment>,
    pub mine: bool,
    pub favourite: bool,
    pub uses: bool,
    pub stars: Option<u8>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackMod {
    pub name: String,
    pub file: String,
    pub size: u64,
    pub page: Option<String>,
    /// GummiHub can download that exact file.
    pub downloadable: bool,
    /// Of the mod of the network where it is.
    pub code: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VersionLine {
    pub id: i64,
    pub number: i64,
    /// How the author of a mod calls it.
    pub label: Option<String>,
    pub state: State,
    pub notes: String,
    pub reason: Option<String>,
    pub at: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Comment {
    pub id: i64,
    pub author: PersonLine,
    pub body: String,
    pub at: i64,
    pub mine: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub handle: String,
    pub name: String,
    pub role: Role,
    /// Only for whoever can see their page.
    pub about: Option<About>,
    pub followers: u32,
    pub publications: Vec<Item>,
    pub following: bool,
    pub friendship: Friendship,
    pub blocked: bool,
    pub is_me: bool,
    /// Only for reviewers.
    pub suspended: Option<String>,
    /// Can send mods with code. Only for reviewers.
    pub trusted: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct About {
    pub bio: String,
    pub since: i64,
    /// Challenges with an approved capture.
    pub challenges: u32,
    /// People who say that they use what they publish.
    pub users: u32,
    pub favourites: Vec<Item>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Friendship {
    None,
    /// By the person who looks.
    Asked,
    Asking,
    Friends,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum News {
    Approved,
    Rejected,
    /// By a reviewer, to its author.
    Withdrawn,
    /// To whoever uses it or has it among their favourites.
    NoLongerAvailable,
    /// A new version of something they use or like, or something new of whom they follow.
    Published,
    Commented,
    CommentRemoved,
    Followed,
    FriendAsked,
    FriendAccepted,
    ReportUpheld,
    ReportDismissed,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Notification {
    pub id: i64,
    pub news: News,
    pub actor: Option<PersonLine>,
    pub code: Option<String>,
    pub title: Option<String>,
    pub text: String,
    pub at: i64,
    pub seen: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Challenge {
    pub id: i64,
    pub title: String,
    pub body: String,
    pub ends_at: i64,
    pub open: bool,
    pub captures: u32,
    pub taken_part: bool,
}

/// A version that waits for a decision, with everything there is to look at.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Waiting {
    pub version: i64,
    pub number: i64,
    pub code: String,
    pub kind: Kind,
    pub title: String,
    pub summary: String,
    pub notes: String,
    pub author: PersonLine,
    pub at: i64,
    pub images: Vec<i64>,
    pub mods: Vec<PackMod>,
    pub challenge: Option<(i64, String)>,
    pub listed: bool,
    /// Only an administrator can decide about their own.
    pub mine: bool,
    pub sheet: Option<Sheet>,
    /// Someone already refused or withdrew that same file.
    pub refused_before: bool,
}

/// A mod that whoever has it should stop using.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recall {
    /// Of its content, as GummiHub knows it. In hexadecimal.
    pub sha256: String,
    pub code: String,
    pub title: String,
    pub reason: String,
    pub at: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ReportLine {
    pub id: i64,
    pub subject: Subject,
    /// The title, the comment or the name.
    pub about: String,
    pub author: PersonLine,
    /// Where the comment is.
    pub code: Option<String>,
    pub reporter: PersonLine,
    pub reason: Reason,
    pub body: String,
    pub at: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RecordLine {
    pub id: i64,
    pub actor: String,
    pub action: String,
    pub subject: String,
    pub note: String,
    pub at: i64,
}

/// Why something was not done. It goes as JSON with a status that is not a success.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Refusal {
    /// There is no session, or it ended.
    SignInNeeded,
    WrongPassword,
    WrongKey,
    /// The account has a second factor.
    CodeNeeded,
    WrongCode,
    HandleTaken,
    BadHandle,
    WeakPassword,
    Suspended,
    NotAllowed,
    NotFound,
    BadText,
    BadPack,
    BadImage,
    /// What there is in the file cannot be read.
    FileUnreadable,
    /// It has programs, installers or other archives.
    FileHasPrograms,
    /// There is nothing inside that GummiHub can install.
    FileNotInstallable,
    FileTooLarge,
    /// It is already in the network.
    FileKnown,
    /// It was withdrawn for being harmful.
    FileRecalled,
    /// What arrived is not what was said.
    FileDiffers,
    /// The file is of another mod, according to its author.
    AnotherMod,
    /// It has code and whoever sends it is not authorised.
    CodeNotAllowed,
    /// Until one of their mods is approved, there is less room for each one.
    NotYet,
    /// One of the mods that it needs is not in the network.
    NeedUnknown,
    BadAddress,
    NotChecked,
    /// A pack without mods that are on, or a capture without a picture.
    Empty,
    /// Someone else published that profile first.
    PublishedByAnother,
    /// The last version still waits for a decision.
    AlreadyWaiting,
    TooManyWaiting,
    OwnContent,
    AlreadyDecided,
    ChallengeClosed,
    ReasonNeeded,
    Blocked,
    /// The profile in the cloud is no longer the one that was going to be replaced.
    Changed,
    CloudFull,
    /// The server does not take more files.
    NoRoom,
    TooFast,
    BadRequest,
    Broken,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Refused {
    pub refusal: Refusal,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_read_however_they_are_typed() {
        for typed in ["ABCD-2345", "abcd2345", " ab cd-23 45 "] {
            assert_eq!(read_code(typed).as_deref(), Some("ABCD-2345"), "{typed}");
        }
        for other in ["", "ABCD-234", "ABCD-23456", "ABCD-234O", "ñBCD-2345"] {
            assert_eq!(read_code(other), None, "{other}");
        }
    }
}
