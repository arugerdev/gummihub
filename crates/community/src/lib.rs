//! What GummiHub and its community server say to each other. Described in `docs/gumminet.md`.

use serde::{Deserialize, Serialize};

pub const MAX_IMAGES: usize = 4;
pub const MAX_IMAGE_BYTES: usize = 700 * 1024;
pub const PAGE: usize = 24;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    /// A shared profile.
    Pack,
    /// A picture of the game, on its own or for a challenge.
    Capture,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    Pending,
    Approved,
    Rejected,
    Withdrawn,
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
    },
    /// With the key that was given when registering. Gives another one.
    Recover {
        handle: String,
        key: String,
        password: String,
    },
    ChangePassword {
        current: String,
        password: String,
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
    /// The GummiPack. Without it, it is a capture.
    #[serde(default)]
    pub pack: Option<String>,
    pub challenge: Option<i64>,
    /// WebP in base64.
    pub images: Vec<String>,
}

/// `POST /v1/call`. Everything else.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum Call {
    Me,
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
    },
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
    pub captures: bool,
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
    Page(Page),
    Publication(Box<Publication>),
    People(Vec<PersonLine>),
    Person(Box<Person>),
    Notifications(Vec<Notification>),
    Challenges(Vec<Challenge>),
    Queue(Vec<Waiting>),
    Reports(Vec<ReportLine>),
    Record(Vec<RecordLine>),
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
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VersionLine {
    pub id: i64,
    pub number: i64,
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
    /// Nobody decides about their own.
    pub mine: bool,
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
    HandleTaken,
    BadHandle,
    WeakPassword,
    Suspended,
    NotAllowed,
    NotFound,
    BadText,
    BadPack,
    BadImage,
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
    /// The server does not take more pictures.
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
