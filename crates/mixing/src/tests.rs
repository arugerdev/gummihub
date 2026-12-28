#![allow(clippy::unwrap_used)]

use super::*;

fn asset(text: &str) -> Asset {
    let sheet = format!(
        "assets:\n- name: file.bin\n  {}",
        text.replace('\n', "\n  ")
    );
    let sheet = Sheet::read(&sheet).unwrap();
    let mut assets = sheet.assets.unwrap();
    assets.remove(0)
}

fn with(asset: &Asset, base: &[u8], files: &[(&str, &str)]) -> Result<Vec<u8>> {
    let ingredient = |name: &str| {
        let found = files.iter().find(|(known, _)| *known == name);
        let found = found.map(|(_, text)| text.as_bytes().to_vec());
        found.ok_or_else(|| MixError::Missing(name.to_owned()))
    };
    mix(
        asset,
        base,
        &Pantry {
            originals: &Originals::default(),
            ingredient: &ingredient,
        },
    )
}

fn table(version: u32, rows: &[&[u8]]) -> Vec<u8> {
    let count = rows.len() as u32;
    [
        &version.to_le_bytes(),
        &count.to_le_bytes(),
        rows.concat().as_slice(),
    ]
    .concat()
}

fn entry(name: &str, data: &[u8], shared: Option<usize>) -> Entry {
    Entry {
        kind: 2,
        index: 0,
        name: bar::name_of(name),
        data: data.to_vec(),
        shared,
    }
}

#[test]
fn two_mods_change_parts_of_the_same_file() {
    let skeleton = |id: u8, bone: u8| [id, 0, 0, 0, bone, 0, 0, 0];
    let bones = table(2, &[&skeleton(1, 5), &skeleton(2, 6)]);
    let original = Bar {
        motionset: 0,
        entries: vec![
            entry("sklt", &bones, None),
            entry("keep", b"other", None),
            entry("same", b"other", Some(1)),
        ],
    };
    let base = original.write().unwrap();
    assert_eq!(Bar::read(&base).unwrap(), original);

    let first = asset(
        "method: binarc
source:
- name: sklt
  type: list
  method: listpatch
  source: [{ name: bones.yml, type: sklt }]",
    );
    let second = asset(
        "method: binarc
source:
- name: keep
  type: List
  method: copy
  source: [{ name: whole.bin }]
- name: new
  type: binary
  method: copy
  source: [{ name: whole.bin }]",
    );
    assert!(first.can_be_mixed() && second.can_be_mixed());
    assert_eq!(first.ingredients(), ["bones.yml"]);
    let bones_file = "- CharacterId: 2\n  Bone1: 0x9\n- CharacterId: 7\n  Bone2: -1\n";
    let made = with(&first, &base, &[("bones.yml", bones_file)]).unwrap();
    let made = with(&second, &made, &[("whole.bin", "mine")]).unwrap();
    let made = Bar::read(&made).unwrap();
    let changed = table(
        2,
        &[
            &skeleton(1, 5),
            &skeleton(2, 9),
            &[7, 0, 0, 0, 0, 0, 0xff, 0xff],
        ],
    );
    let data: Vec<_> = made.entries.iter().map(|e| e.data.as_slice()).collect();
    assert_eq!(data, [changed.as_slice(), b"mine", b"mine", b"mine"]);
    assert_eq!((made.entries[3].kind, &made.entries[3].name), (1, b"new\0"));
}

#[test]
fn the_texts_are_changed_by_number() {
    let texts = asset("method: kh2msg\nsource: [{ name: a.yml, language: en }]");
    let original = message::Messages::from([
        (1, message::encode("Keyblade").unwrap()),
        (2, message::encode("blade").unwrap()),
        (9, message::encode("Sora").unwrap()),
    ]);
    let base = message::write(&original).unwrap();
    assert_eq!(message::read(&base).unwrap(), original);
    // The second one is inside the first.
    assert_eq!(base.len(), 8 + 3 * 8 + 9 + 5);

    let file = "- id: 0x2\n  en: 100\n- id: 3\n  en: |-\n    {:icon button-cross}A\n    {III}{:color #F0F0F080}\n- id: 9\n  it: No\n";
    let made = message::read(&with(&texts, &base, &[("a.yml", file)]).unwrap()).unwrap();
    assert_eq!(made[&2], [0x91, 0x90, 0x90, 0]);
    let order = [0x09, 35, 0x2e, 0x02, 0x76, 0x07, 0xf0, 0xf0, 0xf0, 0x80, 0];
    assert_eq!(made[&3], order);
    assert_eq!((&made[&1], &made[&9]), (&original[&1], &original[&9]));

    let wrong = with(&texts, &base, &[("a.yml", "- id: 1\n  en: 日\n")]);
    assert!(matches!(wrong, Err(MixError::BadText(_))));
}

#[test]
fn each_table_has_its_rules() {
    let change = |kind: &str, base: &[u8], text: &str| tables::change(kind, base, text).unwrap();

    // Without a world, only what is inside the chest changes.
    let chest = |id: u8, item: u8, world: u8| [id, 0, item, 0, 0, world, 3, 0, 0, 0, 0, 0];
    let short =
        |rows: &[[u8; 12]]| [&[3, 0, rows.len() as u8, 0], rows.concat().as_slice()].concat();
    let base = short(&[chest(1, 5, 2), chest(2, 6, 2)]);
    let made = change("trsr", &base, "1: { ItemId: 9 }\n");
    assert_eq!(made, short(&[chest(1, 9, 2), chest(2, 6, 2)]));

    let made = change(
        "objentry",
        &table(3, &[]),
        "9: { ModelName: P_EX100, Fly: true, ObjectType: Boss }\n3: { ObjectId: 3 }\n",
    );
    let rows: Vec<_> = made[8..].chunks(0x60).collect();
    assert_eq!((rows[0][0], rows[1][0], rows[1][4]), (3, 9, 3));
    assert!(rows[1][8..].starts_with(b"P_EX100\0") && rows[1][0x48] == 0b1000);

    let row = |id: u8| -> [u8; 24] { std::array::from_fn(|at| if at == 0 { id } else { 0 }) };
    let items = |ids: &[u8]| {
        let rows: Vec<_> = ids.iter().map(|id| row(*id)).collect();
        let rows: Vec<_> = rows.iter().map(|row| row.as_slice()).collect();
        [table(6, &rows), table(0, &[])].concat()
    };
    let made = change(
        "item",
        &items(&[1, 2]),
        "Items:\n- { Id: 7, InsertBefore: 2 }\n- { Id: 8, InsertAfter: 1 }\n- { Id: 9 }\n",
    );
    assert_eq!(made, items(&[1, 8, 7, 2, 9]));

    let form = |form: u8, level: u8, ability: u8| [form << 4 | level, 0, ability, 0, 0, 0, 0, 0];
    let base = table(2, &[&form(1, 1, 4), &form(1, 2, 5), &form(2, 1, 6)]);
    let said = "Valor:\n- { FormLevel: 2, Ability: 8, Experience: 300, GrowthAbilityLevel: 1 }\n";
    let made = change("fmlv", &base, said);
    assert_eq!(made[16..24], [1 << 4 | 2, 1, 8, 0, 44, 1, 0, 0]);
    assert!(tables::change("fmlv", &base, "Final: [{ FormLevel: 1 }]").is_err());

    let empty = [table(2, &[]), vec![0; 14 * 4 + 13 * 4]].concat();
    let made = change("lvup", &empty, "Donald:\n  2: { Exp: 40, Strength: 3 }\n");
    // Donald is the second one, after Sora's number of levels.
    assert_eq!(made[8..20], [0, 0, 0, 0, 16, 0, 0, 0, 17, 0, 0, 0]);
    assert_eq!(made[68..72], [2, 0, 0, 0]);
    assert_eq!(made[88..93], [40, 0, 0, 0, 3]);

    let made = change("bons", &table(2, &[]), "4:\n  Goofy: { HpIncrease: 5 }\n");
    assert_eq!(made[8..12], [4, 3, 5, 0]);
    assert!(tables::change("bons", &table(2, &[]), "4: { Pluto: {} }").is_err());
    assert!(tables::change("cmd", &table(2, &[]), "- { Id: 70000 }").is_err());
    assert!(tables::change("cmd", b"short", "").is_err());
}

#[test]
fn what_is_not_known_is_not_mixed() {
    for text in [
        "method: bdscript\nsource: [{ name: a.bdscript }]",
        "method: kh2msg\nsource: [{ name: a.yml, language: jp }]",
        "method: kh2msg\nsource: [{ name: a.yml }]",
        "method: listpatch\nsource: [{ name: a.yml, type: shop }]",
        "method: binarc\nsource: []",
        "method: binarc\nsource:\n- { name: a, type: Bdx, method: bdscript, source: [{ name: b }] }",
        "method: binarc\nsource:\n- { name: a, type: other, method: copy, source: [{ name: b }] }",
    ] {
        assert!(!asset(text).can_be_mixed(), "{text}");
    }
    let internal = asset("method: copy\nsource: [{ name: 00battle.bin, type: internal }]");
    assert!(internal.can_be_mixed() && internal.whole().is_none());
    assert!(matches!(
        with(&internal, b"", &[]),
        Err(MixError::NotInGame(_))
    ));
    assert_eq!(asset("source: [{ name: a.bin }]").whole(), Some("a.bin"));
}
