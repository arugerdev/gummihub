use gummi_community::{
    Access, Browse, Call, CloudChange, CloudContent, CloudLine, Friendship, Kind,
    MAX_FIRST_MOD_BYTES, Me, ModFile, ModSheet, News, Notification, Page, Permission, Person,
    Publication, Reason, Refusal, Reply, Role, Sent, State, Subject, Submission,
};
use gummi_contents::hex;
use sha2::{Digest, Sha256};
use tempfile::TempDir;

use crate::check::tests::webp;
use crate::community::{Account, Community, Room, Trouble};
use crate::copies;
use crate::db::{Pool, values};
use crate::guard::Guard;
use crate::second::now_code;
use crate::store::{Given, Store};

const PACK: &str = include_str!("../../../docs/schemas/ejemplo.gummipack");
const PASSWORD: &str = "una clave de prueba";

/// With tables of its own, that are deleted at the end.
struct Town {
    community: Community,
    dir: TempDir,
}

impl Drop for Town {
    fn drop(&mut self) {
        self.community.pool.drop_all();
    }
}

macro_rules! ask {
    ($town:expr, $who:expr, $call:expr, $kind:ident) => {
        match $town.community.call($who, $call).unwrap() {
            Reply::$kind(value) => value,
            other => panic!("{other:?}"),
        }
    };
}

impl Town {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let store = Store::Folder(dir.path().join("files"));
        Self::with(dir, store, room(1 << 30))
    }

    fn with(dir: TempDir, store: Store, room: Room) -> Self {
        let database = std::env::var("GUMMINET_TEST_DATABASE").unwrap();
        let mut bytes = [0; 8];
        getrandom::fill(&mut bytes).unwrap();
        let schema = format!("test_{}", u64::from_le_bytes(bytes));
        let pool = Pool::new(&database, &schema).unwrap();
        Self {
            community: Community::open(pool, store, Guard::new("a secret"), room).unwrap(),
            dir,
        }
    }

    fn person(&self, handle: &str, role: Role) -> Account {
        let session = self.community.access(register(handle), None).unwrap();
        self.community.set_role(handle, role).unwrap();
        // As if they had signed in with a second factor.
        self.community.sql("UPDATE session SET strong = true");
        let token = session.unwrap().token;
        self.community.viewer(Some(&token)).unwrap().unwrap()
    }

    fn did(&self, who: &Account, call: Call) {
        assert!(matches!(
            self.community.call(Some(who), call).unwrap(),
            Reply::Done
        ));
    }

    fn refuses(&self, who: Option<&Account>, call: Call) -> Refusal {
        refusal(self.community.call(who, call))
    }

    fn sees(&self, who: Option<&Account>, code: &str) -> Publication {
        *ask!(self, who, publication(code), Publication)
    }

    fn me(&self, who: &Account) -> Me {
        ask!(self, Some(who), Call::Me, Me)
    }

    fn news(&self, who: &Account) -> Vec<Notification> {
        ask!(self, Some(who), Call::Notifications, Notifications)
    }

    fn page(&self, who: Option<&Account>, browse: Browse) -> Page {
        ask!(self, who, Call::Browse(browse), Page)
    }

    fn decide(&self, who: &Account, approve: bool) {
        let queue = ask!(self, Some(who), Call::Queue, Queue);
        let call = Call::Decide {
            version: queue[0].version,
            approve,
            reason: if approve { "" } else { "No es tuyo" }.into(),
            checked: true,
        };
        self.did(who, call);
    }

    /// With an approved version.
    fn published(&self, author: &Account, reviewer: &Account) -> String {
        let code = self.community.publish(author, pack("Llaves"));
        self.decide(reviewer, true);
        code.unwrap().code
    }
}

fn room(all: i64) -> Room {
    Room { all, mods: None }
}

fn refusal<T>(result: Result<T, Trouble>) -> Refusal {
    match result {
        Err(Trouble::Refused(refusal)) => refusal,
        Err(other) => panic!("{other}"),
        Ok(_) => panic!("it was done"),
    }
}

fn register(handle: &str) -> Access {
    Access::Register {
        handle: handle.into(),
        password: PASSWORD.into(),
    }
}

fn sign_in(handle: &str, password: &str) -> Access {
    Access::SignIn {
        handle: handle.into(),
        password: password.into(),
        code: None,
    }
}

fn publication(code: &str) -> Call {
    Call::Publication { code: code.into() }
}

fn pack(title: &str) -> Submission {
    use base64::Engine;
    Submission {
        title: title.into(),
        summary: "Colección de otoño".into(),
        notes: String::new(),
        listed: true,
        pack: Some(PACK.into()),
        sheet: None,
        code: None,
        challenge: None,
        images: vec![base64::engine::general_purpose::STANDARD.encode(webp(&[]))],
        game: None,
    }
}

fn capture() -> Submission {
    Submission {
        pack: None,
        ..pack("Mi captura")
    }
}

fn words(words: &str) -> Browse {
    Browse {
        words: words.into(),
        ..Browse::default()
    }
}

fn withdraw(code: &str, reason: &str) -> Call {
    Call::Withdraw {
        code: code.into(),
        version: None,
        reason: reason.into(),
        urgent: false,
    }
}

#[test]
#[ignore = "needs PostgreSQL"]
fn a_pack_is_published_reviewed_found_updated_and_withdrawn() {
    let town = Town::new();
    let author = town.person("ana", Role::Member);
    let reviewer = town.person("rita", Role::Reviewer);
    let reader = town.person("leo", Role::Member);
    let follow = Call::Follow {
        handle: "ana".into(),
        on: true,
    };
    town.did(&reader, follow);

    // In quarantine only its author and the reviewers know that it exists.
    let code = town
        .community
        .publish(&author, pack("Llaves"))
        .unwrap()
        .code;
    let image = ask!(town, Some(&reviewer), Call::Queue, Queue)[0].images[0];
    for who in [None, Some(&reader)] {
        assert_eq!(town.refuses(who, publication(&code)), Refusal::NotFound);
        assert_eq!(refusal(town.community.pack(&code)), Refusal::NotFound);
        assert_eq!(refusal(town.community.image(who, image)), Refusal::NotFound);
        assert!(town.page(who, Browse::default()).items.is_empty());
    }
    assert_eq!(town.me(&author).publications[0].state, State::Pending);
    assert!(town.community.image(Some(&author), image).is_ok());

    town.decide(&reviewer, true);
    let given = town.community.image(None, image).unwrap();
    assert!(matches!(given, Given::Bytes(bytes) if bytes == webp(&[])));
    // What is imported is the pack that was published.
    let typed = code.to_lowercase().replace('-', " ");
    assert_eq!(
        town.community.pack(&typed).unwrap(),
        PACK.replace("\r\n", "\n")
    );
    assert_eq!(town.sees(None, &code).mods.len(), 2);
    for found in ["coleccion", "LLAVES ana", ""] {
        assert_eq!(town.page(None, words(found)).items.len(), 1, "{found}");
    }
    for other in ["zzz", "%", "_"] {
        assert!(town.page(None, words(other)).items.is_empty(), "{other}");
    }
    assert_eq!(town.news(&reader)[0].news, News::Published);

    // A second version does not take the place of the first until it is approved.
    town.did(
        &reader,
        Call::Use {
            code: code.clone(),
            on: true,
        },
    );
    let again = town.community.publish(&author, pack("Llaves 2")).unwrap();
    assert_eq!(again.code, code);
    assert_eq!(
        refusal(town.community.publish(&author, pack("Llaves 3"))),
        Refusal::AlreadyWaiting
    );
    assert_eq!(town.sees(Some(&reader), &code).item.title, "Llaves");
    assert_eq!(town.sees(Some(&reader), &code).versions.len(), 1);
    town.decide(&reviewer, false);
    assert_eq!(town.sees(Some(&reader), &code).item.title, "Llaves");
    let mine = &town.me(&author).publications[0];
    assert_eq!(mine.reason.as_deref(), Some("No es tuyo"));
    assert!(mine.visible);
    // Nobody can publish the profile of someone else as theirs.
    assert_eq!(
        refusal(town.community.publish(&reader, pack("Mío"))),
        Refusal::PublishedByAnother
    );

    assert_eq!(
        town.refuses(Some(&reviewer), withdraw(&code, " ")),
        Refusal::ReasonNeeded
    );
    town.did(&reviewer, withdraw(&code, "Derechos"));
    assert_eq!(town.refuses(None, publication(&code)), Refusal::NotFound);
    assert_eq!(refusal(town.community.pack(&code)), Refusal::NotFound);
    assert_eq!(
        refusal(town.community.image(None, image)),
        Refusal::NotFound
    );
    assert_eq!(town.news(&reader)[0].news, News::NoLongerAvailable);
    let told = &town.news(&author)[0];
    assert_eq!(
        (told.news, told.text.as_str()),
        (News::Withdrawn, "Derechos")
    );
}

#[test]
#[ignore = "needs PostgreSQL"]
fn an_unlisted_one_is_only_found_with_its_code() {
    let town = Town::new();
    let author = town.person("ana", Role::Member);
    let reviewer = town.person("rita", Role::Reviewer);
    let mut hidden = pack("Secreto");
    hidden.listed = false;
    let code = town.community.publish(&author, hidden).unwrap().code;
    town.decide(&reviewer, true);
    assert!(town.page(None, Browse::default()).items.is_empty());
    let person = Call::Person {
        handle: "ana".into(),
    };
    assert!(ask!(town, None, person, Person).publications.is_empty());
    assert_eq!(town.sees(None, &code).item.title, "Secreto");
}

#[test]
#[ignore = "needs PostgreSQL"]
fn nobody_does_what_their_role_does_not_allow() {
    let town = Town::new();
    let member = town.person("ana", Role::Member);
    let reviewer = town.person("rita", Role::Reviewer);
    let admin = town.person("alba", Role::Admin);
    let code = town
        .community
        .publish(&reviewer, pack("Llaves"))
        .unwrap()
        .code;
    let version = ask!(town, Some(&admin), Call::Queue, Queue)[0].version;
    let decide = || Call::Decide {
        version,
        approve: true,
        reason: String::new(),
        checked: false,
    };
    let suspend = |handle: &str| Call::Suspend {
        handle: handle.into(),
        reason: Some("Abuso".into()),
    };
    let role = |handle: &str| Call::SetRole {
        handle: handle.into(),
        role: Role::Admin,
    };
    let challenge = || Call::CreateChallenge {
        title: "Reto".into(),
        body: "Sin daño".into(),
        days: 7,
    };

    for call in [
        Call::Queue,
        decide(),
        Call::Reports,
        suspend("rita"),
        role("ana"),
        challenge(),
        Call::Record,
    ] {
        assert_eq!(town.refuses(None, call.clone()), Refusal::SignInNeeded);
        assert_eq!(town.refuses(Some(&member), call), Refusal::NotAllowed);
    }
    assert_eq!(
        town.refuses(Some(&member), withdraw(&code, "x")),
        Refusal::NotFound
    );
    // Nor a reviewer about their own, about another one, or about roles.
    assert_eq!(town.refuses(Some(&reviewer), decide()), Refusal::OwnContent);
    for call in [suspend("alba"), role("rita"), Call::Record] {
        assert_eq!(town.refuses(Some(&reviewer), call), Refusal::NotAllowed);
    }
    assert_eq!(
        town.refuses(Some(&admin), role("alba")),
        Refusal::OwnContent
    );

    town.did(&admin, decide());
    assert_eq!(
        town.refuses(Some(&admin), decide()),
        Refusal::AlreadyDecided
    );
    town.did(&admin, suspend("rita"));
    // What they published goes with them, and comes back with them.
    assert_eq!(town.refuses(None, publication(&code)), Refusal::NotFound);
    assert_eq!(
        refusal(town.community.access(sign_in("rita", PASSWORD), None)),
        Refusal::Suspended
    );
    town.did(
        &admin,
        Call::Suspend {
            handle: "rita".into(),
            reason: None,
        },
    );
    assert_eq!(town.sees(None, &code).item.title, "Llaves");
    let record = ask!(town, Some(&admin), Call::Record, Record);
    let actions: Vec<_> = record.iter().take(3).map(|l| l.action.as_str()).collect();
    assert_eq!(actions, ["restore", "suspend", "approve"]);
}

#[test]
#[ignore = "needs PostgreSQL"]
fn people_like_comment_report_befriend_and_block() {
    let town = Town::new();
    let author = town.person("ana", Role::Member);
    let reviewer = town.person("rita", Role::Reviewer);
    let reader = town.person("leo", Role::Member);
    let code = town.published(&author, &reviewer);
    let rate = |stars| Call::Rate {
        code: code.clone(),
        stars,
    };
    let comment = |body: &str| Call::Comment {
        code: code.clone(),
        body: body.into(),
    };

    assert_eq!(town.refuses(None, comment("Hola")), Refusal::SignInNeeded);
    assert_eq!(
        town.refuses(Some(&author), rate(Some(5))),
        Refusal::OwnContent
    );
    assert_eq!(
        town.refuses(Some(&reader), rate(Some(6))),
        Refusal::BadRequest
    );
    town.did(&reader, rate(Some(5)));
    town.did(&reader, rate(Some(4)));
    town.did(
        &reader,
        Call::Favourite {
            code: code.clone(),
            on: true,
        },
    );
    town.did(&reader, comment("Muy feo"));
    let seen = town.sees(Some(&reader), &code);
    assert_eq!((seen.item.rating, seen.item.ratings), (Some(4.0), 1));
    assert!(seen.favourite && seen.comments[0].mine);
    assert_eq!(town.news(&author)[0].news, News::Commented);

    // A comment is reported, a reviewer removes it, and whoever reported it knows.
    let id = seen.comments[0].id;
    let report = || Call::Report {
        subject: Subject::Comment { id },
        reason: Reason::Abuse,
        body: String::new(),
    };
    town.did(&author, report());
    town.did(&author, report());
    let remove = |reason: &str| Call::RemoveComment {
        id,
        reason: reason.into(),
    };
    assert_eq!(
        town.refuses(Some(&author), remove("x")),
        Refusal::NotAllowed
    );
    town.did(&reviewer, remove("Insulto"));
    let reports = ask!(town, Some(&reviewer), Call::Reports, Reports);
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].about, "Muy feo");
    town.did(
        &reviewer,
        Call::Resolve {
            id: reports[0].id,
            upheld: true,
            note: String::new(),
        },
    );
    assert!(town.sees(None, &code).comments.is_empty());
    assert_eq!(town.news(&author)[0].news, News::ReportUpheld);
    assert_eq!(town.news(&reader)[0].news, News::CommentRemoved);

    // The page of someone is theirs and of their friends unless they make it public.
    let befriend = |handle: &str, on| Call::Befriend {
        handle: handle.into(),
        on,
    };
    let page = |who| -> Person {
        *ask!(
            town,
            who,
            Call::Person {
                handle: "ana".into()
            },
            Person
        )
    };
    assert!(page(None).about.is_none());
    town.did(&reader, befriend("ana", true));
    assert!(page(Some(&reader)).about.is_none());
    town.did(&author, befriend("leo", true));
    let friend = page(Some(&reader));
    assert_eq!(friend.friendship, Friendship::Friends);
    assert!(friend.about.is_some() && page(None).about.is_none());

    town.did(
        &author,
        Call::Block {
            handle: "leo".into(),
            on: true,
        },
    );
    assert_eq!(page(Some(&reader)).friendship, Friendship::None);
    for call in [comment("Otra vez"), befriend("ana", true), rate(Some(1))] {
        assert_eq!(town.refuses(Some(&reader), call), Refusal::Blocked);
    }
}

#[test]
#[ignore = "needs PostgreSQL"]
fn a_challenge_takes_captures_until_it_ends() {
    let town = Town::new();
    let author = town.person("ana", Role::Member);
    let reviewer = town.person("rita", Role::Reviewer);
    let create = Call::CreateChallenge {
        title: "Sin daño".into(),
        body: "Vence a un jefe".into(),
        days: 3,
    };
    town.did(&reviewer, create);
    let id = ask!(town, None, Call::Challenges, Challenges)[0].id;
    let capture = || Submission {
        pack: None,
        challenge: Some(id),
        ..pack("Mi captura")
    };
    town.community.publish(&author, capture()).unwrap();
    town.decide(&reviewer, true);
    let challenge = &ask!(town, Some(&author), Call::Challenges, Challenges)[0];
    assert!(challenge.taken_part && challenge.captures == 1);
    let browse = Browse {
        kind: Kind::Capture,
        challenge: Some(id),
        ..Browse::default()
    };
    assert_eq!(town.page(None, browse).items.len(), 1);
    town.did(&reviewer, Call::CloseChallenge { id });
    assert_eq!(
        refusal(town.community.publish(&author, capture())),
        Refusal::ChallengeClosed
    );
}

#[test]
#[ignore = "needs PostgreSQL"]
fn an_account_is_only_entered_with_its_password_or_its_key() {
    let town = Town::new();
    let access = |access, token: Option<&str>| town.community.access(access, token);
    let first = access(register("ana"), None).unwrap().unwrap();
    let key = first.recovery_key.unwrap();
    assert_eq!(refusal(access(register("ana"), None)), Refusal::HandleTaken);
    for bad in ["an", "Ana", "ana ", "-ana", "aña", "a.b"] {
        assert_eq!(refusal(access(register(bad), None)), Refusal::BadHandle);
    }
    for (handle, password) in [("ana", "otra clave larga"), ("eva", PASSWORD)] {
        assert_eq!(
            refusal(access(sign_in(handle, password), None)),
            Refusal::WrongPassword
        );
    }
    let recover = |key: &str| Access::Recover {
        handle: "ana".into(),
        key: key.into(),
        password: "una clave nueva".into(),
    };
    assert_eq!(refusal(access(recover("ABC"), None)), Refusal::WrongKey);
    let second = access(recover(&key.to_lowercase()), None).unwrap().unwrap();
    // The key is for once, and whoever was in is out.
    assert_eq!(refusal(access(recover(&key), None)), Refusal::WrongKey);
    let viewer = |token: &str| town.community.viewer(Some(token));
    assert_eq!(refusal(viewer(&first.token)), Refusal::SignInNeeded);
    assert!(viewer(&second.token).unwrap().is_some());
    access(Access::SignOut, Some(&second.token)).unwrap();
    assert_eq!(refusal(viewer(&second.token)), Refusal::SignInNeeded);

    let third = access(sign_in("ana", "una clave nueva"), None).unwrap();
    town.community.sql("UPDATE session SET expires_at = 1");
    assert_eq!(
        refusal(viewer(&third.unwrap().token)),
        Refusal::SignInNeeded
    );
    // Guessing has a limit even from many addresses.
    let mut tries = (0..30).map(|_| refusal(access(sign_in("ana", "otra clave larga"), None)));
    assert!(tries.any(|refusal| refusal == Refusal::TooFast));
}

fn put(town: &Town, who: &Account, after: Option<i64>, pack: &str) -> Result<CloudLine, Trouble> {
    let change = CloudChange {
        after,
        content: CloudContent::Profile(pack.into()),
    };
    town.community.save(who, &change)
}

#[test]
#[ignore = "needs PostgreSQL"]
fn a_profile_of_the_cloud_only_changes_from_its_last_revision() {
    let town = Town::new();
    let (ana, eva) = (
        town.person("ana", Role::Member),
        town.person("eva", Role::Admin),
    );
    let first = put(&town, &ana, None, PACK).unwrap();
    assert_eq!(refusal(put(&town, &ana, None, PACK)), Refusal::Changed);
    let second = put(&town, &ana, Some(first.revision), PACK).unwrap();
    let stale = put(&town, &ana, Some(first.revision), PACK);
    assert_eq!(refusal(stale), Refusal::Changed);
    assert_eq!(refusal(put(&town, &ana, None, "{}")), Refusal::BadPack);
    for (text, right) in [(r#"{"theme":"dark"}"#, true), ("[1]", false)] {
        let content = CloudContent::Settings(text.into());
        let change = CloudChange {
            after: None,
            content,
        };
        assert_eq!(town.community.save(&ana, &change).is_ok(), right);
    }
    // Not even an administrator sees them, and theirs can have the same identifier.
    assert!(ask!(town, Some(&eva), Call::Cloud, Cloud).is_empty());
    assert_eq!(
        refusal(town.community.saved(&eva, &first.id)),
        Refusal::NotFound
    );
    put(&town, &eva, None, PACK).unwrap();
    let id = first.id;
    town.did(&ana, Call::CloudRemove { id: id.clone() });
    assert!(town.community.saved(&eva, &id).is_ok());
    let gone = put(&town, &ana, Some(second.revision), PACK);
    assert_eq!(refusal(gone), Refusal::NotFound);
}

#[test]
#[ignore = "needs PostgreSQL"]
fn deleting_an_account_leaves_nothing_of_it() {
    let town = Town::new();
    let (ana, reviewer) = (
        town.person("ana", Role::Member),
        town.person("rosa", Role::Reviewer),
    );
    let code = town.published(&ana, &reviewer);
    let other = town.community.publish(&reviewer, capture()).unwrap().code;
    town.community
        .sql("UPDATE version SET state = 'approved', decided_at = 1");
    town.did(
        &ana,
        Call::Comment {
            code: other.clone(),
            body: "Hola".into(),
        },
    );
    put(&town, &ana, None, PACK).unwrap();
    let kept = ask!(town, Some(&ana), Call::Export, Export);
    assert_eq!(kept["account"]["handle"], "ana");
    for (part, count) in [
        ("versions", 1),
        ("images", 1),
        ("cloud", 1),
        ("comments", 1),
    ] {
        assert_eq!(kept[part].as_array().unwrap().len(), count, "{part}");
    }

    let session = town.community.access(sign_in("ana", PASSWORD), None);
    let token = session.unwrap().unwrap().token;
    let erase = |password: &str| {
        let password = password.into();
        let access = Access::Erase { password };
        town.community.access(access, Some(&token))
    };
    assert_eq!(refusal(erase("otra clave larga")), Refusal::WrongPassword);
    assert!(erase(PASSWORD).unwrap().is_none());
    assert_eq!(refusal(erase(PASSWORD)), Refusal::SignInNeeded);
    assert_eq!(town.refuses(None, publication(&code)), Refusal::NotFound);
    assert!(town.sees(None, &other).comments.is_empty());
    // Nobody can pass for them.
    let again = || town.community.access(register("ana"), None);
    assert_eq!(refusal(again()), Refusal::HandleTaken);
    town.community.sql("UPDATE erased SET at = 1");
    town.community.purge().unwrap();
    assert!(again().is_ok());
}

#[test]
#[ignore = "needs PostgreSQL"]
fn only_friends_know_the_steam_account() {
    let town = Town::new();
    let [ana, leo, eva] = ["ana", "leo", "eva"].map(|who| town.person(who, Role::Member));
    let befriend = |handle: &str, on| Call::Befriend {
        handle: handle.into(),
        on,
    };
    let meet = |steam: &str| Call::Meet {
        steam: steam.into(),
    };
    let sees = |who: &Account, steam: &str| -> Vec<_> {
        let friends = ask!(town, Some(who), meet(steam), Friends);
        friends.into_iter().map(|f| (f.handle, f.steam)).collect()
    };
    let (one, two) = ("76561197960265729", "76561197960265730");
    town.did(&ana, befriend("leo", true));
    // Having asked for it is not enough.
    assert!(sees(&ana, one).is_empty() && sees(&leo, two).is_empty());
    town.did(&leo, befriend("ana", true));
    assert_eq!(sees(&leo, two), [("ana".into(), Some(one.into()))]);
    assert_eq!(sees(&ana, one), [("leo".into(), Some(two.into()))]);
    assert!(sees(&eva, "76561197960265731").is_empty());
    for wrong in ["", "1", "-76561197960265729", "76561202255233024", "ana"] {
        assert_eq!(town.refuses(Some(&ana), meet(wrong)), Refusal::BadRequest);
    }
    assert_eq!(town.refuses(None, meet(one)), Refusal::SignInNeeded);
    let mine = ask!(town, Some(&ana), Call::Export, Export);
    assert_eq!(mine["account"]["steam"], one);
    // Whoever stops playing is forgotten, and so is a friend that is not one any more.
    town.community
        .sql("UPDATE account SET steam_at = 1 WHERE handle = 'ana'");
    town.community.purge().unwrap();
    assert_eq!(sees(&leo, two), [("ana".into(), None)]);
    town.did(&ana, befriend("leo", false));
    assert!(sees(&ana, one).is_empty());
}

#[test]
#[ignore = "needs PostgreSQL"]
fn what_is_over_is_deleted_in_time() {
    let town = Town::new();
    let (author, reviewer) = (
        town.person("ana", Role::Member),
        town.person("rosa", Role::Admin),
    );
    let kept = town.published(&author, &reviewer);
    let over = town.community.publish(&author, capture()).unwrap().code;
    town.decide(&reviewer, false);
    town.community.purge().unwrap();
    assert_eq!(town.me(&author).publications.len(), 2);
    let ago =
        "UPDATE version SET closed_at = extract(epoch FROM now()) - 91 * 86400, decided_at = 1;";
    town.community.sql(ago);
    town.community.purge().unwrap();
    let left = town.me(&author).publications;
    assert!(left.len() == 1 && left[0].code == kept && over != kept);
    assert!(!ask!(town, Some(&reviewer), Call::Record, Record).is_empty());
}

#[test]
#[ignore = "needs PostgreSQL"]
fn a_copy_brings_everything_back_except_deleted_accounts() {
    let town = Town::new();
    let folder = town.dir.path().join("copias ñ");
    let (ana, reviewer) = (
        town.person("ana", Role::Member),
        town.person("rosa", Role::Reviewer),
    );
    town.person("eva", Role::Member);
    let code = town.published(&ana, &reviewer);
    let image = town.sees(None, &code).images[0];
    let old = folder.join("gumminet-20200101-000000.copy");
    let foreign = folder.join("gumminet-2020.copy");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(&old, "").unwrap();
    std::fs::write(&foreign, "").unwrap();
    copies::back_up(&town.community, &folder).unwrap();
    assert!(!old.exists() && foreign.exists());
    let copy = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.is_file() && *path != foreign)
        .unwrap();
    let restore = |path: &std::path::Path| copies::restore(&town.community, path.to_str().unwrap());

    town.community.erase("eva").unwrap();
    town.did(&ana, withdraw(&code, ""));
    let mut damaged = std::fs::read(&copy).unwrap();
    let middle = damaged.len() / 2;
    damaged[middle] ^= 1;
    let bad = folder.join("bad.copy");
    std::fs::write(&bad, damaged).unwrap();
    assert!(restore(&bad).is_err());
    assert_eq!(town.me(&ana).publications[0].state, State::Withdrawn);
    // Also what was no longer in the store.
    std::fs::remove_dir_all(town.dir.path().join("files")).unwrap();

    restore(&copy).unwrap();
    assert_eq!(town.sees(None, &code).images, [image]);
    assert!(town.community.image(None, image).is_ok());
    let enters = |handle| town.community.access(sign_in(handle, PASSWORD), None);
    assert!(enters("ana").is_ok());
    assert_eq!(refusal(enters("eva")), Refusal::WrongPassword);
    let again = town.community.access(register("eva"), None);
    assert_eq!(refusal(again), Refusal::HandleTaken);
    // What is new does not collide with what came back.
    town.person("nueva", Role::Member);

    let kept = |town: &Town| {
        let query = "SELECT 1 FROM pg_namespace WHERE starts_with(nspname::text, $1)";
        let prefix = format!("{}_before_", town.community.pool.schema);
        let look = |db: &crate::db::Db| db.exists(query, &values![&prefix]);
        town.community.pool.look(look).unwrap()
    };
    assert!(kept(&town));
    let before = "ALTER SCHEMA {} RENAME TO {}";
    let query = "SELECT nspname::text FROM pg_namespace WHERE starts_with(nspname::text, $1)";
    let schema = town.community.pool.schema.clone();
    let prefix = format!("{schema}_before_");
    let name: String = town
        .community
        .pool
        .look(|db| db.one(query, &values![&prefix], |row| row.get(0)))
        .unwrap();
    let rename = before
        .replacen("{}", &name, 1)
        .replacen("{}", &format!("{prefix}1"), 1);
    town.community.sql(&rename);
    town.community.purge().unwrap();
    assert!(!kept(&town));
}

#[test]
#[ignore = "needs PostgreSQL"]
fn the_copy_of_the_day_goes_to_the_store_and_comes_back_from_there() {
    let town = Town::new();
    let ana = town.person("ana", Role::Member);
    put(&town, &ana, None, PACK).unwrap();
    town.community.keep().unwrap();
    let copies = copies::list(&town.community).unwrap();
    town.community.sql("DELETE FROM cloud");
    copies::restore(&town.community, &copies[0]).unwrap();
    assert_eq!(ask!(town, Some(&ana), Call::Cloud, Cloud).len(), 1);

    let query = "SELECT tablename::text FROM pg_tables WHERE schemaname = $1 ORDER BY 1";
    let schema = &town.community.pool.schema;
    let look = |db: &crate::db::Db| db.all(query, &values![schema], |row| row.get::<String>(0));
    let mut known = [&copies::COPIED[..], &copies::NOT_COPIED].concat();
    known.sort_unstable();
    assert_eq!(town.community.pool.look(look).unwrap(), known);
}

#[test]
#[ignore = "needs PostgreSQL"]
fn pictures_leave_the_store_with_what_had_them() {
    let town = Town::new();
    let (ana, rosa) = (
        town.person("ana", Role::Member),
        town.person("rosa", Role::Reviewer),
    );
    town.published(&ana, &rosa);
    let names = || town.community.store.names("images").unwrap();
    assert_eq!(names().len(), 1);
    town.community.publish(&ana, pack("Llaves")).unwrap();
    assert_eq!(
        refusal(town.community.publish(&ana, pack("Llaves"))),
        Refusal::AlreadyWaiting
    );
    assert_eq!(names().len(), 2);
    // One that was left halfway.
    town.community.store.put("images/1", b"").unwrap();
    let leave = |due: i64| {
        town.community
            .sql(&format!("UPDATE leftover SET due = {due}"))
    };
    town.community
        .sql("INSERT INTO leftover VALUES ('images/1', 0)");
    leave(i64::MAX);
    town.community.purge().unwrap();
    assert_eq!(names().len(), 3);
    leave(0);
    town.community.purge().unwrap();
    assert_eq!(names().len(), 2);
    town.community.erase("ana").unwrap();
    assert!(names().is_empty());
}

#[test]
#[ignore = "needs PostgreSQL"]
fn there_is_a_limit_of_room_and_of_haste_for_all_the_copies_of_the_server() {
    let dir = TempDir::new().unwrap();
    let store = Store::Folder(dir.path().join("files"));
    let town = Town::with(dir, store, room(webp(&[]).len() as i64));
    let ana = town.person("ana", Role::Member);
    town.community.publish(&ana, capture()).unwrap();
    assert_eq!(
        refusal(town.community.publish(&ana, capture())),
        Refusal::NoRoom
    );

    let database = std::env::var("GUMMINET_TEST_DATABASE").unwrap();
    let another = Community::open(
        Pool::new(&database, &town.community.pool.schema).unwrap(),
        Store::Folder(town.dir.path().join("files")),
        Guard::new("a secret"),
        room(0),
    )
    .unwrap();
    let done = std::thread::scope(|scope| {
        let threads = [&town.community, &another, &town.community, &another];
        let tries = threads.map(|community| {
            scope.spawn(|| {
                let register = || community.spend(crate::guard::Act::Register, "10.0.0.1");
                (0..10).filter(|_| register().is_ok()).count()
            })
        });
        tries
            .map(|thread| thread.join().unwrap())
            .iter()
            .sum::<usize>()
    });
    assert_eq!(done, 10);
}

const SCRIPT: (&str, &[u8]) = ("Reloj/Scripts/main.lua", b"os.execute('dir')");

/// One of the files of a mod, and what is said about it.
fn archive(name: &str, files: &[(&str, &[u8])]) -> (ModFile, Vec<u8>) {
    use std::io::Write;
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (path, content) in files {
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file(*path, options).unwrap();
        writer.write_all(content).unwrap();
    }
    let bytes = writer.finish().unwrap().into_inner();
    let file = ModFile {
        name: name.into(),
        size: bytes.len() as u64,
        sha256: hex(&Sha256::digest(&bytes)),
    };
    (file, bytes)
}

/// A PAK with one file of the game, that says `text`.
fn content(text: &str) -> (ModFile, Vec<u8>) {
    let entry = gummi_contents::pak::Entry {
        name: "KINGDOM HEARTS III/Content/Reloj.uasset".into(),
        size: text.len() as u64,
        sha1: sha1::Sha1::digest(text).into(),
    };
    let mut bytes = std::io::Cursor::new(Vec::new());
    let open = |_| Ok(text.as_bytes());
    gummi_contents::pak::write(&mut bytes, &[entry], open).unwrap();
    let name = format!("{text}.pak");
    archive("mod.zip", &[(&name, bytes.get_ref())])
}

fn a_mod(title: &str, file: Option<ModFile>) -> Submission {
    Submission {
        pack: None,
        images: Vec::new(),
        sheet: Some(ModSheet {
            version: "1.0".into(),
            authors: "Ana".into(),
            permission: match file {
                Some(_) => Permission::Own,
                None => Permission::LinkOnly,
            },
            permission_note: String::new(),
            page: Some("https://www.nexusmods.com/kingdomhearts3/mods/1".into()),
            needs: vec!["UE4SS".into()],
            file,
        }),
        ..pack(title)
    }
}

impl Town {
    fn sends(
        &self,
        who: &Account,
        submission: Submission,
        bytes: &[u8],
    ) -> Result<(String, i64), Trouble> {
        let Sent { code, upload } = self.community.publish(who, submission)?;
        let version = upload.unwrap().version;
        self.community.receive(who, version, bytes)?;
        self.community.check_file(who, version)?;
        Ok((code, version))
    }

    fn enters(&self, handle: &str) -> Account {
        let session = self.community.access(sign_in(handle, PASSWORD), None);
        let token = session.unwrap().unwrap().token;
        self.community.viewer(Some(&token)).unwrap().unwrap()
    }

    fn gets(&self, who: Option<&Account>, version: i64) -> Option<Vec<u8>> {
        match self.community.file(who, version) {
            Ok(Given::Bytes(bytes)) => Some(bytes),
            Err(Trouble::Refused(Refusal::NotFound)) => None,
            _ => panic!("it is in a folder"),
        }
    }

    fn files(&self) -> usize {
        let names = |folder| self.community.store.names(folder).unwrap().len();
        names("mods") + names("incoming")
    }
}

#[test]
#[ignore = "needs PostgreSQL"]
fn a_mod_is_in_quarantine_until_a_person_approves_it() {
    let town = Town::new();
    let ana = town.person("ana", Role::Member);
    let leo = town.person("leo", Role::Member);
    let rita = town.person("rita", Role::Reviewer);
    let (file, bytes) = content("uno");

    let sent = town
        .community
        .publish(&ana, a_mod("Reloj", Some(file.clone())));
    let version = sent.unwrap().upload.unwrap().version;
    // Until it arrives nobody reviews it, and only whoever announced it can send it.
    assert!(ask!(town, Some(&rita), Call::Queue, Queue).is_empty());
    let other = town.community.receive(&leo, version, &bytes);
    assert_eq!(refusal(other), Refusal::NotFound);
    let early = town.community.check_file(&ana, version);
    assert_eq!(refusal(early), Refusal::FileDiffers);
    assert!(town.me(&ana).publications.is_empty());

    let (code, version) = town
        .sends(&ana, a_mod("Reloj", Some(file.clone())), &bytes)
        .unwrap();
    // Whoever did not get the answer can ask again.
    town.community.check_file(&ana, version).unwrap();
    assert_eq!(town.gets(Some(&leo), version), None);
    assert_eq!(town.gets(None, version), None);
    assert_eq!(town.refuses(None, publication(&code)), Refusal::NotFound);
    assert_eq!(town.gets(Some(&rita), version), Some(bytes.clone()));
    let waiting = &ask!(town, Some(&rita), Call::Queue, Queue)[0];
    let sheet = waiting.sheet.as_ref().unwrap();
    assert_eq!(sheet.report.as_ref().unwrap().mods, ["uno"]);
    assert_eq!(sheet.file.as_ref(), Some(&file));

    let approve = |checked| Call::Decide {
        version,
        approve: true,
        reason: String::new(),
        checked,
    };
    assert_eq!(
        town.refuses(Some(&rita), approve(false)),
        Refusal::NotChecked
    );
    town.did(&rita, approve(true));
    assert_eq!(town.gets(None, version), Some(bytes.clone()));
    let mods = Browse {
        kind: Kind::Mod,
        ..words("RELOJ")
    };
    assert_eq!(town.page(None, mods).items[0].code, code);

    // The same in another mod, and what does not arrive as it was announced.
    let again = town.community.publish(&leo, a_mod("Mío", Some(file)));
    assert_eq!(refusal(again), Refusal::FileKnown);
    let (repacked, inside) = {
        let mut files = Vec::new();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        std::io::Read::read_to_end(&mut zip.by_index(0).unwrap(), &mut files).unwrap();
        archive("otro.zip", &[("uno.pak", &files), ("leeme.txt", b"mio")])
    };
    let same = town.sends(&leo, a_mod("Mío", Some(repacked.clone())), &inside);
    assert_eq!(refusal(same), Refusal::FileKnown);
    let (next, next_bytes) = content("dos");
    let wrong = town.sends(&leo, a_mod("Otro", Some(next.clone())), &inside);
    assert_eq!(refusal(wrong), Refusal::FileDiffers);

    // An update is reviewed again, and meanwhile the one before is there.
    let update = Submission {
        code: Some(code.clone()),
        ..a_mod("Reloj 2", Some(next))
    };
    assert_eq!(
        refusal(town.community.publish(&leo, update.clone())),
        Refusal::NotFound
    );
    town.sends(&ana, update, &next_bytes).unwrap();
    assert_eq!(town.sees(None, &code).item.title, "Reloj");
    town.decide(&rita, true);
    assert_eq!(town.sees(None, &code).versions.len(), 2);
    assert_eq!(town.files(), 2);
}

/// The example, with only one mod: the one inside `bytes`, which says that it is from `source`.
fn pack_with(bytes: &[u8], source: &str) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut inside = Vec::new();
    std::io::Read::read_to_end(&mut zip.by_index(0).unwrap(), &mut inside).unwrap();
    let mut pack: serde_json::Value = serde_json::from_str(PACK).unwrap();
    pack["mods"].as_array_mut().unwrap().truncate(1);
    let entry = &mut pack["mods"][0];
    entry["sha256"] = hex(&Sha256::digest(&inside)).into();
    entry["source"] = serde_json::from_str(source).unwrap();
    pack.to_string()
}

#[test]
#[ignore = "needs PostgreSQL"]
fn a_code_says_what_it_takes_to_install_it() {
    let town = Town::new();
    let ana = town.person("ana", Role::Member);
    let rita = town.person("rita", Role::Reviewer);
    let (first, first_bytes) = content("uno");
    let (second, second_bytes) = content("dos");
    let release = |code: &str, number| Call::Release {
        code: code.into(),
        number,
    };
    let (code, _) = town
        .sends(&ana, a_mod("Reloj", Some(first.clone())), &first_bytes)
        .unwrap();
    assert_eq!(town.refuses(None, release(&code, None)), Refusal::NotFound);
    town.decide(&rita, true);
    let update = Submission {
        code: Some(code.clone()),
        ..a_mod("Reloj 2", Some(second.clone()))
    };
    town.sends(&ana, update, &second_bytes).unwrap();
    // The one that waits does not count.
    let last = || ask!(town, None, release(&code, None), Release);
    assert_eq!((last().number, last().file), (1, Some(first.clone())));
    town.decide(&rita, true);
    assert_eq!((last().number, last().file), (2, Some(second)));
    let before = ask!(town, None, release(&code, Some(1)), Release);
    assert_eq!((before.file, before.mods), (Some(first), 1));
    assert_eq!(town.gets(None, before.version).as_ref(), Some(&first_bytes));
    let item = &town.sees(None, &code).item;
    assert_eq!((item.number, item.label.as_deref()), (2, Some("1.0")));
    assert_eq!(item.size, Some(second_bytes.len() as u64));

    // A pack says where its mods are, even if whoever sent it did not know or lied.
    let sends_pack = |text: String| {
        let submission = Submission {
            pack: Some(text),
            ..pack("Perfil")
        };
        let sent = town.community.publish(&ana, submission).unwrap();
        town.decide(&rita, true);
        sent.code
    };
    let lie = r#"{"provider": "github", "project": "otra/cosa", "release": "1", "file": "a.zip"}"#;
    let shared = sends_pack(pack_with(&first_bytes, lie));
    let shown = &town.sees(None, &shared).mods[0];
    assert_eq!(
        (shown.code.as_ref(), shown.downloadable),
        (Some(&code), true)
    );
    let origin = |shared: &str| {
        let text = town.community.pack(shared).unwrap();
        let pack = gummi_packages::Pack::parse(&text, "kh3").unwrap();
        pack.origins.into_values().next()
    };
    let found = origin(&shared).unwrap();
    assert_eq!(found.project(), code);
    assert_eq!(found.release().unwrap().tag, "1");

    let listed = || ask!(town, None, Call::Releases, Releases);
    assert_eq!(listed().len(), 1);
    assert_eq!(listed()[0].number, 2);
    // One that is not listed is only told by whoever already has its code.
    town.community
        .sql("UPDATE publication SET listed = false WHERE kind = 'mod'");
    assert!(listed().is_empty());
    assert_eq!(origin(&shared).unwrap().project(), "otra/cosa");
    town.did(&ana, withdraw(&shared, ""));
    let said = format!(
        r#"{{"provider": "gumminet", "project": "{code}", "release": "1", "file": "mod.zip"}}"#
    );
    town.community.sql("UPDATE publication SET pack_id = NULL");
    let told = sends_pack(pack_with(&first_bytes, &said));
    assert_eq!(origin(&told).unwrap().project(), code);
    town.did(&ana, withdraw(&code, ""));
    assert_eq!(origin(&told), None);
    assert_eq!(
        town.refuses(None, release(&code, Some(1))),
        Refusal::NotFound
    );
}

#[test]
#[ignore = "needs PostgreSQL"]
fn the_mods_can_be_somewhere_else_that_is_not_always_there() {
    let dir = TempDir::new().unwrap();
    let place = |name: &str| dir.path().join(name);
    let (own, mods) = (place("own"), place("mods"));
    let (file, bytes) = content("uno");
    let store = Store::Apart {
        own: Box::new(Store::Folder(own.clone())),
        mods: Box::new(Store::Folder(mods.clone())),
    };
    let limits = Room {
        all: 1 << 20,
        mods: Some(file.size as i64 * 3 / 2),
    };
    let mut town = Town::with(dir, store, limits);
    let ana = town.person("ana", Role::Member);
    let rita = town.person("rita", Role::Reviewer);
    let (code, version) = town
        .sends(&ana, a_mod("Reloj", Some(file)), &bytes)
        .unwrap();
    town.decide(&rita, true);
    assert_eq!(town.gets(None, version), Some(bytes));
    let count = |folder: &std::path::Path| std::fs::read_dir(folder).unwrap().count();
    assert_eq!(
        (count(&mods.join("mods")), own.join("mods").exists()),
        (1, false)
    );
    let (next, _) = content("dos");
    let full = town.community.publish(&ana, a_mod("Otro", Some(next)));
    assert_eq!(refusal(full), Refusal::NoRoom);

    // Without it, the day still has its copy, and what is left there is deleted another day.
    town.did(&ana, withdraw(&code, ""));
    town.community.sql(
        "UPDATE version SET closed_at = 1;
         INSERT INTO leftover VALUES ('images/1', 0)",
    );
    town.community.store.put("images/1", b"").unwrap();
    let mut away = |mods: Store| {
        town.community.store = Store::Apart {
            own: Box::new(Store::Folder(own.clone())),
            mods: Box::new(mods),
        };
        town.community.keep()
    };
    let nobody = Store::bucket("http://127.0.0.1:1", "auto", "town", "key", "secret");
    assert!(away(nobody.unwrap()).is_err());
    assert_eq!(
        (count(&own.join("copies")), count(&own.join("images"))),
        (1, 0)
    );
    assert_eq!(count(&mods.join("mods")), 1);
    away(Store::Folder(mods.clone())).unwrap();
    assert_eq!(count(&mods.join("mods")), 0);
}

#[test]
#[ignore = "needs PostgreSQL"]
fn code_and_programs_do_not_come_from_just_anyone() {
    let town = Town::new();
    let ana = town.person("ana", Role::Member);
    let alba = town.person("alba", Role::Admin);
    let rita = town.person("rita", Role::Reviewer);
    let (file, bytes) = archive("Reloj.zip", &[SCRIPT]);
    let sends = |who: &Account| town.sends(who, a_mod("Reloj", Some(file.clone())), &bytes);
    assert_eq!(refusal(sends(&ana)), Refusal::CodeNotAllowed);
    let trust = |on| Call::Trust {
        handle: "ana".into(),
        on,
    };
    assert_eq!(town.refuses(Some(&rita), trust(true)), Refusal::NotAllowed);
    town.did(&alba, trust(true));
    let trusted = town.enters("ana");
    let (code, _) = sends(&trusted).unwrap();
    let queue = ask!(town, Some(&rita), Call::Queue, Queue);
    let report = queue[0].sheet.as_ref().unwrap().report.as_ref().unwrap();
    assert_eq!((report.code.len(), report.signs.len()), (1, 1));
    town.did(&trusted, withdraw(&code, ""));

    let program: (&str, &[u8]) = ("Reloj/instalar.png", b"MZ\x90");
    let (bad, bad_bytes) = archive("Reloj.zip", &[SCRIPT, program]);
    let refused = town.sends(&trusted, a_mod("Reloj", Some(bad)), &bad_bytes);
    assert_eq!(refusal(refused), Refusal::FileHasPrograms);
    let (empty, empty_bytes) = archive("nada.zip", &[("leeme.txt", b"hola")]);
    let refused = town.sends(&ana, a_mod("Nada", Some(empty)), &empty_bytes);
    assert_eq!(refusal(refused), Refusal::FileNotInstallable);
    // Only the one that had been taken is left.
    assert_eq!(town.files(), 1);

    let mut large = file.clone();
    large.size = MAX_FIRST_MOD_BYTES + 1;
    let large = town.community.publish(&ana, a_mod("Grande", Some(large)));
    assert_eq!(refusal(large), Refusal::NotYet);

    // An administrator can approve their own, and it is written.
    sends(&rita).unwrap();
    let version = ask!(town, Some(&rita), Call::Queue, Queue)[0].version;
    let decide = Call::Decide {
        version,
        approve: true,
        reason: String::new(),
        checked: true,
    };
    assert_eq!(town.refuses(Some(&rita), decide), Refusal::OwnContent);
    town.decide(&alba, false);
    sends(&alba).unwrap();
    assert!(ask!(town, Some(&alba), Call::Queue, Queue)[0].refused_before);
    town.decide(&alba, true);
    let record = ask!(town, Some(&alba), Call::Record, Record);
    assert_eq!(record[0].action, "approveOwn");
}

#[test]
#[ignore = "needs PostgreSQL"]
fn a_link_has_no_file_and_says_what_it_needs() {
    let town = Town::new();
    let ana = town.person("ana", Role::Member);
    let alba = town.person("alba", Role::Admin);
    let sent = town.community.publish(&ana, a_mod("Trajes", None)).unwrap();
    assert!(sent.upload.is_none());
    town.decide(&alba, true);
    let needing = |need: &str| {
        let mut submission = a_mod("Con trajes", None);
        submission.sheet.as_mut().unwrap().needs = vec![need.into()];
        town.community.publish(&ana, submission)
    };
    assert_eq!(refusal(needing("ZZZZ-2222")), Refusal::NeedUnknown);
    let other = needing(&sent.code).unwrap().code;
    town.decide(&alba, true);
    let need = &town.sees(None, &other).sheet.unwrap().needs[0];
    assert_eq!(
        (need.name.as_str(), need.code.as_ref()),
        ("Trajes", Some(&sent.code))
    );
    let mut without = a_mod("Sin página", None);
    without.sheet.as_mut().unwrap().page = None;
    let without = town.community.publish(&ana, without);
    assert_eq!(refusal(without), Refusal::BadAddress);
}

#[test]
#[ignore = "needs PostgreSQL"]
fn what_is_harmful_is_told_and_does_not_come_back() {
    let town = Town::new();
    let folder = town.dir.path().join("copias");
    let ana = town.person("ana", Role::Member);
    let rita = town.person("rita", Role::Reviewer);
    let (file, bytes) = content("uno");
    let (code, version) = town
        .sends(&ana, a_mod("Reloj", Some(file.clone())), &bytes)
        .unwrap();
    town.decide(&rita, true);
    copies::back_up(&town.community, &folder).unwrap();
    let copy = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path());
    let copy = copy.into_iter().find(|path| path.is_file()).unwrap();
    // Even if its author takes it away first.
    town.did(&ana, withdraw(&code, ""));
    let urgent = |reason: &str| Call::Withdraw {
        code: code.clone(),
        version: None,
        reason: reason.into(),
        urgent: true,
    };
    assert_eq!(town.refuses(Some(&ana), urgent("x")), Refusal::NotAllowed);
    assert_eq!(
        town.refuses(Some(&rita), urgent(" ")),
        Refusal::ReasonNeeded
    );
    town.did(&rita, urgent("Borra partidas"));
    let recalls = || ask!(town, None, Call::Recalls, Recalls);
    let told = recalls();
    assert_eq!((told.len(), told[0].reason.as_str()), (1, "Borra partidas"));
    let again = town.sends(&ana, a_mod("Reloj", Some(file)), &bytes);
    assert_eq!(refusal(again), Refusal::FileRecalled);

    town.community.sql("UPDATE version SET closed_at = 1");
    town.community.purge().unwrap();
    assert_eq!((town.files(), recalls()), (0, told.clone()));
    // Going back to when it was approved brings its file, but not to be used.
    copies::restore(&town.community, copy.to_str().unwrap()).unwrap();
    assert_eq!(recalls(), told);
    assert_eq!(town.refuses(None, publication(&code)), Refusal::NotFound);
    assert_eq!(town.gets(None, version), None);
    assert_eq!(town.gets(Some(&rita), version), Some(bytes));
    town.did(&rita, Call::EndRecall { code });
    assert!(recalls().is_empty());
}

#[test]
#[ignore = "needs PostgreSQL"]
fn what_never_arrives_and_what_does_not_fit_leave_nothing() {
    let dir = TempDir::new().unwrap();
    let store = Store::Folder(dir.path().join("files"));
    let (file, bytes) = content("uno");
    let town = Town::with(dir, store, room(file.size as i64 * 3 / 2));
    let ana = town.person("ana", Role::Member);
    let (next, _) = content("dos");
    let sent = town
        .community
        .publish(&ana, a_mod("Reloj", Some(file.clone())));
    let version = sent.unwrap().upload.unwrap().version;
    town.community.receive(&ana, version, &bytes).unwrap();
    // The room is taken since it is announced, and announcing another leaves the first.
    let full = town
        .community
        .publish(&ana, a_mod("Otro", Some(next.clone())));
    assert_eq!(refusal(full), Refusal::NoRoom);
    town.community
        .sql("UPDATE version SET sent_at = 1; UPDATE leftover SET due = 0");
    town.community.purge().unwrap();
    assert!(town.me(&ana).publications.is_empty());
    assert_eq!(town.files(), 0);
    town.community
        .publish(&ana, a_mod("Otro", Some(next)))
        .unwrap();
}

#[test]
#[ignore = "needs PostgreSQL"]
fn a_role_only_counts_with_a_second_factor() {
    let town = Town::new();
    let access = |access, token: Option<&str>| town.community.access(access, token);
    let first = access(register("ana"), None).unwrap().unwrap();
    let key = first.recovery_key.clone().unwrap();
    town.community.set_role("ana", Role::Admin).unwrap();
    let viewer = |token: &str| town.community.viewer(Some(token)).unwrap().unwrap();
    let ana = viewer(&first.token);
    assert_eq!(town.refuses(Some(&ana), Call::Queue), Refusal::NotAllowed);
    let me = town.me(&ana);
    assert!(me.locked && me.role == Role::Admin && !me.second_factor);

    let begin = |password: &str| Access::BeginSecondFactor {
        password: password.into(),
    };
    let token = Some(first.token.as_str());
    assert_eq!(
        refusal(access(begin("otra clave larga"), token)),
        Refusal::WrongPassword
    );
    let begun = access(begin(PASSWORD), token).unwrap().unwrap();
    let address = begun.authenticator.unwrap();
    let secret = address.split("secret=").nth(1).unwrap();
    let secret = secret.split('&').next().unwrap();
    let confirm = |code: String| Access::ConfirmSecondFactor { code };
    let wrong = access(confirm(now_code(secret, 50)), token);
    assert_eq!(refusal(wrong), Refusal::WrongCode);
    let used = now_code(secret, 0);
    let second = access(confirm(used.clone()), token).unwrap().unwrap();
    let ana = viewer(&second.token);
    assert!(ask!(town, Some(&ana), Call::Queue, Queue).is_empty());

    // From now on the password is not enough, and each code is for once.
    let with = |code: Option<String>| Access::SignIn {
        handle: "ana".into(),
        password: PASSWORD.into(),
        code,
    };
    assert_eq!(refusal(access(with(None), None)), Refusal::CodeNeeded);
    assert_eq!(refusal(access(with(Some(used)), None)), Refusal::WrongCode);
    let third = access(with(Some(now_code(secret, 1))), None).unwrap();
    assert!(viewer(&third.unwrap().token).reviews());

    // The key does not give the role away, and the console can turn the second factor off.
    let recover = Access::Recover {
        handle: "ana".into(),
        key,
        password: PASSWORD.into(),
    };
    let back = access(recover, None).unwrap().unwrap();
    assert!(!viewer(&back.token).reviews());
    assert_eq!(refusal(access(with(None), None)), Refusal::CodeNeeded);
    town.community.end_second("ana").unwrap();
    assert!(access(with(None), None).is_ok());
}

#[test]
#[ignore = "needs PostgreSQL"]
fn the_website_shows_only_what_anyone_can_see_and_nobody_writes_in_its_pages() {
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    let town = Town::new();
    let ana = town.person("ana", Role::Member);
    let rita = town.person("rita", Role::Reviewer);
    let send = |title: &str, listed: bool| {
        let (file, bytes) = content(title);
        let submission = Submission {
            title: format!("<script>{title}</script>"),
            listed,
            ..a_mod(title, Some(file))
        };
        town.sends(&ana, submission, &bytes).unwrap().0
    };
    let approved = |title: &str, listed: bool| {
        let code = send(title, listed);
        town.decide(&rita, true);
        code
    };
    let seen = approved("visto", true);
    let unlisted = approved("suelto", false);
    let harmful = approved("retirado", true);
    town.did(&rita, withdraw(&harmful, "Es de otra persona"));
    let pack = town.published(&ana, &rita);
    let waiting = send("espera", true);

    let database = std::env::var("GUMMINET_TEST_DATABASE").unwrap();
    let open = || {
        let pool = Pool::new(&database, &town.community.pool.schema)?;
        let store = Store::Folder(town.dir.path().join("files"));
        Community::open(pool, store, Guard::new("a secret"), room(1 << 30))
    };
    // Outside the runtime, because its connections cannot be closed inside.
    let server = std::sync::Arc::new(crate::http::Server::new(
        open().unwrap(),
        None,
        None,
        None,
        None,
    ));
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let ask = |address: &str| {
        let request = Request::get(address).body(Body::empty()).unwrap();
        let router = crate::http::router(std::sync::Arc::clone(&server));
        runtime.block_on(async {
            let answer = router.oneshot(request).await.unwrap();
            let (status, headers) = (answer.status(), answer.headers().clone());
            let body = to_bytes(answer.into_body(), 1 << 20).await.unwrap();
            (status, headers, String::from_utf8(body.to_vec()).unwrap())
        })
    };

    let (status, headers, list) = ask("/es/mods");
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["cache-control"], "public, max-age=0, s-maxage=60");
    assert!(headers.contains_key("content-security-policy"));
    assert!(list.contains(&seen) && list.contains("&lt;script&gt;visto"));
    for hidden in [&unlisted, &harmful, &waiting, &pack] {
        assert!(!list.contains(hidden.as_str()), "{list}");
    }
    let (_, _, found) = ask("/en/mods?q=%22%3E%3Cscript%3E&order=rated");
    assert!(!found.contains("<script"), "{found}");

    let (_, _, page) = ask(&format!("/en/mods/{}", seen.to_lowercase()));
    assert!(page.contains(&seen) && !page.contains("<script"), "{page}");
    let (status, _, page) = ask(&format!("/en/mods/{unlisted}"));
    assert!(status == StatusCode::OK && page.contains("noindex"));
    for hidden in [&harmful, &waiting, &pack] {
        let (status, headers, _) = ask(&format!("/en/mods/{hidden}"));
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(headers["cache-control"], "no-store");
    }
    for page in ["/es/rules", "/en/privacy"] {
        assert_eq!(ask(page).0, StatusCode::OK, "{page}");
    }
    // The answers of the programs are not kept.
    assert_eq!(ask("/v1").1["cache-control"], "no-store");
    drop(runtime);
}

#[test]
#[ignore = "needs a PostgreSQL"]
fn each_game_has_its_own_publications() {
    let town = Town::new();
    let author = town.person("autora", Role::Member);
    let reviewer = town.person("revisora", Role::Reviewer);
    let code = town.published(&author, &reviewer);
    let found = |game: Option<&str>| {
        let browse = Browse {
            game: game.map(Into::into),
            ..Browse::default()
        };
        town.page(None, browse).items.len()
    };
    // Whoever does not say it is from when there was only one.
    assert_eq!((found(None), found(Some("kh3"))), (1, 1));
    let unknown = Browse {
        game: Some("kh99".into()),
        ..Browse::default()
    };
    assert_eq!(
        town.refuses(None, Call::Browse(unknown)),
        Refusal::BadRequest
    );

    town.community.sql("UPDATE publication SET game = 'kh99'");
    assert_eq!(found(None), 0);
    // Whoever has the code still finds it.
    assert_eq!(town.sees(None, &code).item.code, code);
}
