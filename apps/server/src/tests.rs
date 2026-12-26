use gummi_community::{
    Access, Browse, Call, CloudChange, CloudContent, CloudLine, Friendship, Me, News, Notification,
    Page, Person, Publication, Reason, Refusal, Reply, Role, State, Subject, Submission,
};
use tempfile::TempDir;

use crate::check::tests::webp;
use crate::community::{Account, Community, Trouble};
use crate::copies;
use crate::db::{Pool, values};
use crate::guard::Guard;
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
        Self::with(dir, store, 1 << 30)
    }

    fn with(dir: TempDir, store: Store, room: i64) -> Self {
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
        };
        self.did(who, call);
    }

    /// With an approved version.
    fn published(&self, author: &Account, reviewer: &Account) -> String {
        let code = self.community.publish(author, pack("Llaves")).unwrap();
        self.decide(reviewer, true);
        code
    }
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
        challenge: None,
        images: vec![base64::engine::general_purpose::STANDARD.encode(webp(&[]))],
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
    let code = town.community.publish(&author, pack("Llaves")).unwrap();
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
    assert_eq!(again, code);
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
    let code = town.community.publish(&author, hidden).unwrap();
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
    let code = town.community.publish(&reviewer, pack("Llaves")).unwrap();
    let version = ask!(town, Some(&admin), Call::Queue, Queue)[0].version;
    let decide = || Call::Decide {
        version,
        approve: true,
        reason: String::new(),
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
        captures: true,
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
    let other = town.community.publish(&reviewer, capture()).unwrap();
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
fn what_is_over_is_deleted_in_time() {
    let town = Town::new();
    let (author, reviewer) = (
        town.person("ana", Role::Member),
        town.person("rosa", Role::Admin),
    );
    let kept = town.published(&author, &reviewer);
    let over = town.community.publish(&author, capture()).unwrap();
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
    let town = Town::with(dir, store, webp(&[]).len() as i64);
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
        0,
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
