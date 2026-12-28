//! The tables of Kingdom Hearts II with its objects, abilities and levels. A mod says which rows
//! it changes, by the names that OpenKH gives to the fields. What a row does not say is zero.

use serde_json::{Map, Value};

use crate::MixError;
use crate::bytes::{Reader, size};

type Row = Map<String, Value>;

#[derive(Clone, Copy)]
enum Kind {
    Int(usize),
    /// A byte that can also be written with its name.
    Name(&'static [&'static str]),
    /// Each name is a bit.
    Bits(usize, &'static [&'static str]),
    Float,
    Text(usize),
    /// Several numbers of the same size.
    Several(usize, usize),
}

use Kind::{Bits, Float, Int, Name, Several, Text};

type Fields = &'static [(&'static str, Kind)];

impl Kind {
    fn size(self) -> usize {
        match self {
            Int(size) | Bits(size, _) | Text(size) => size,
            Name(_) => 1,
            Float => 4,
            Several(size, count) => size * count,
        }
    }

    fn encode(self, value: &Value, to: &mut [u8]) -> Option<()> {
        match self {
            Int(_) => put(to, number(value)?),
            Name(names) => {
                let named = |text: &str| names.iter().position(|n| n.eq_ignore_ascii_case(text));
                let found = value.as_str().and_then(named);
                put(
                    to,
                    found.map_or_else(|| number(value), |at| at.try_into().ok())?,
                )
            }
            Bits(_, names) => {
                let mut bits = 0;
                match value.as_str() {
                    Some(text) => {
                        for part in text.split(',').map(str::trim) {
                            let found = names.iter().position(|n| n.eq_ignore_ascii_case(part));
                            bits |= match found {
                                Some(at) => 1 << at,
                                None => number(&Value::from(part))?,
                            };
                        }
                    }
                    None => bits = number(value)?,
                }
                put(to, bits)
            }
            Float => {
                let text = value.as_str().and_then(|text| text.parse().ok());
                let value = text.or_else(|| value.as_f64())? as f32;
                to.copy_from_slice(&value.to_le_bytes());
                Some(())
            }
            Text(size) => {
                let text = value.as_str()?;
                // The last byte says where it ends.
                (text.len() < size && text.is_ascii()).then(|| {
                    to[..text.len()].copy_from_slice(text.as_bytes());
                })
            }
            Several(size, count) => {
                let values = value.as_array().filter(|values| values.len() <= count)?;
                for (value, to) in values.iter().zip(to.chunks_mut(size)) {
                    put(to, number(value)?)?;
                }
                Some(())
            }
        }
    }
}

fn number(value: &Value) -> Option<i64> {
    match value {
        Value::Bool(value) => Some((*value).into()),
        // `0000` arrives with decimals.
        Value::Number(value) => value.as_i64().or_else(|| {
            let whole = value.as_f64().filter(|value| value.fract() == 0.0)?;
            Some(whole as i64)
        }),
        Value::String(text) => match text.strip_prefix("0x").or(text.strip_prefix("0X")) {
            Some(digits) => i64::from_str_radix(digits, 16).ok(),
            None => text.parse().ok(),
        },
        _ => None,
    }
}

/// With or without a sign, whatever fits.
fn put(to: &mut [u8], value: i64) -> Option<()> {
    let limit = 1i64 << (8 * to.len());
    (-limit / 2..limit).contains(&value).then(|| {
        let size = to.len();
        to.copy_from_slice(&value.to_le_bytes()[..size]);
    })
}

const TREASURE: Fields = &[
    ("Id", Int(2)),
    ("ItemId", Int(2)),
    ("Type", Name(&["Chest", "Event"])),
    ("World", Int(1)),
    ("Room", Int(1)),
    ("RoomChestIndex", Int(1)),
    ("EventId", Int(2)),
    ("OverallChestIndex", Int(2)),
];

const ITEM: Fields = &[
    ("Id", Int(2)),
    (
        "Type",
        Name(&[
            "Consumable",
            "Boost",
            "Keyblade",
            "Staff",
            "Shield",
            "PingWeapon",
            "AuronWeapon",
            "BeastWeapon",
            "JackWeapon",
            "DummyWeapon",
            "RikuWeapon",
            "SimbaWeapon",
            "JackSparrowWeapon",
            "TronWeapon",
            "Armor",
            "Accessory",
            "Synthesis",
            "Recipe",
            "Magic",
            "Ability",
            "Summon",
            "Form",
            "Map",
            "Report",
        ]),
    ),
    ("Flag0", Int(1)),
    ("Flag1", Int(1)),
    ("Rank", Name(&["C", "B", "A", "S"])),
    ("StatEntry", Int(2)),
    ("Name", Int(2)),
    ("Description", Int(2)),
    ("ShopBuy", Int(2)),
    ("ShopSell", Int(2)),
    ("Command", Int(2)),
    ("Slot", Int(2)),
    ("Picture", Int(2)),
    ("Icon1", Int(1)),
    ("Icon2", Int(1)),
];

const ITEM_STATS: Fields = &[
    ("Id", Int(2)),
    ("Ability", Int(2)),
    ("Attack", Int(1)),
    ("Magic", Int(1)),
    ("Defense", Int(1)),
    ("AbilityPoints", Int(1)),
    ("Unknown08", Int(1)),
    ("FireResistance", Int(1)),
    ("IceResistance", Int(1)),
    ("LightningResistance", Int(1)),
    ("DarkResistance", Int(1)),
    ("Unknown0d", Int(1)),
    ("GeneralResistance", Int(1)),
    ("Unknown", Int(1)),
];

const COMMAND: Fields = &[
    ("Id", Int(2)),
    ("Execute", Int(2)),
    ("Argument", Int(2)),
    ("SubMenu", Int(1)),
    (
        "CmdIcon",
        Name(&[
            "Null", "Attack", "Magic", "Item", "Form", "Summon", "Friend", "Limit",
        ]),
    ),
    ("MessageId", Int(4)),
    (
        "Flags",
        Bits(
            4,
            &[
                "Cursor",
                "Land",
                "Force",
                "Combo",
                "Battle",
                "Secure",
                "Require",
                "NoCombo",
                "Drive",
                "Short",
                "DisableSora",
                "DisableRoxas",
                "DisableLionSora",
                "DisableLimitForm",
                "Unused",
                "DisableSkateboard",
                "InBattleOnly",
            ],
        ),
    ),
    ("Range", Float),
    ("Dir", Float),
    ("DirRange", Float),
    ("Cost", Int(1)),
    (
        "CmdCamera",
        Name(&["Null", "Watch", "LockOn", "WatchLockOn"]),
    ),
    ("Priority", Int(1)),
    ("CmdReceiver", Name(&["Player", "Target", "Both"])),
    ("Time", Int(2)),
    ("Require", Int(2)),
    ("Mark", Int(1)),
    ("CmdAction", Name(&["Null", "Idle", "Jump"])),
    ("ReactionCount", Int(2)),
    ("DistRange", Int(2)),
    ("Score", Int(2)),
    ("DisableForm", Int(2)),
    ("Group", Int(1)),
    ("Reserve", Int(1)),
];

const SKELETON: Fields = &[
    ("CharacterId", Int(4)),
    ("Bone1", Int(2)),
    ("Bone2", Int(2)),
];

const ATTACK: Fields = &[
    ("SubId", Int(2)),
    ("Id", Int(2)),
    (
        "Type",
        Name(&[
            "NormalAttack",
            "PierceArmor",
            "Guard",
            "SGuard",
            "Special",
            "Cure",
            "CCure",
        ]),
    ),
    ("CriticalAdjust", Int(1)),
    ("Power", Int(2)),
    ("Team", Int(1)),
    ("Element", Int(1)),
    ("EnemyReaction", Int(1)),
    ("EffectOnHit", Int(1)),
    ("KnockbackStrength1", Int(2)),
    ("KnockbackStrength2", Int(2)),
    ("Unknown", Int(2)),
    (
        "Flags",
        Bits(
            1,
            &[
                "BGHit",
                "LimitPAX",
                "Land",
                "CapturePAX",
                "ThankYou",
                "KillBoss",
            ],
        ),
    ),
    ("RefactSelf", Name(&["Reflect", "Guard", "Nothing"])),
    ("RefactOther", Name(&["Reflect", "Guard", "Nothing"])),
    ("ReflectedMotion", Int(1)),
    ("ReflectHitBack", Int(2)),
    ("ReflectAction", Int(4)),
    ("ReflectHitSound", Int(4)),
    ("ReflectRC", Int(2)),
    ("ReflectRange", Int(1)),
    ("ReflectAngle", Int(1)),
    ("DamageEffect", Int(1)),
    ("Switch", Int(1)),
    ("Interval", Int(2)),
    ("FloorCheck", Int(1)),
    ("DriveDrain", Int(1)),
    ("RevengeDamage", Int(1)),
    (
        "AttackTrReaction",
        Name(&["Attack", "Charge", "Crash", "Wall"]),
    ),
    ("ComboGroup", Int(1)),
    ("RandomEffect", Int(1)),
    (
        "Kind",
        Bits(1, &["ComboFinisher", "AirComboFinisher", "ReactionCommand"]),
    ),
    ("HpDrain", Int(1)),
];

const BONUS: Fields = &[
    ("RewardId", Int(1)),
    ("CharacterId", Int(1)),
    ("HpIncrease", Int(1)),
    ("MpIncrease", Int(1)),
    ("DriveGaugeUpgrade", Int(1)),
    ("ItemSlotUpgrade", Int(1)),
    ("AccessorySlotUpgrade", Int(1)),
    ("ArmorSlotUpgrade", Int(1)),
    ("BonusItem1", Int(2)),
    ("BonusItem2", Int(2)),
    ("Padding", Int(4)),
];

const ENEMY: Fields = &[
    ("Id", Int(2)),
    ("Level", Int(2)),
    ("Health", Several(2, 32)),
    ("MaxDamage", Int(2)),
    ("MinDamage", Int(2)),
    ("PhysicalWeakness", Int(2)),
    ("FireWeakness", Int(2)),
    ("IceWeakness", Int(2)),
    ("ThunderWeakness", Int(2)),
    ("DarkWeakness", Int(2)),
    ("LightWeakness", Int(2)),
    ("GeneralWeakness", Int(2)),
    ("Experience", Int(2)),
    ("Prize", Int(2)),
    ("BonusLevel", Int(2)),
];

const START: Fields = &[
    ("Id", Int(2)),
    ("Character", Int(1)),
    ("Hp", Int(1)),
    ("Mp", Int(1)),
    ("Ap", Int(1)),
    ("Strength", Int(1)),
    ("Magic", Int(1)),
    ("Defense", Int(1)),
    ("ArmorSlotMax", Int(1)),
    ("AccessorySlotMax", Int(1)),
    ("ItemSlotMax", Int(1)),
    ("Items", Several(2, 32)),
    ("Padding", Several(1, 52)),
];

const PRIZE: Fields = &[
    ("Id", Int(2)),
    ("SmallHpOrbs", Int(1)),
    ("BigHpOrbs", Int(1)),
    ("BigMoneyOrbs", Int(1)),
    ("MediumMoneyOrbs", Int(1)),
    ("SmallMoneyOrbs", Int(1)),
    ("SmallMpOrbs", Int(1)),
    ("BigMpOrbs", Int(1)),
    ("SmallDriveOrbs", Int(1)),
    ("BigDriveOrbs", Int(1)),
    ("Padding", Int(1)),
    ("Item1", Int(2)),
    ("Item1Percentage", Int(2)),
    ("Item2", Int(2)),
    ("Item2Percentage", Int(2)),
    ("Item3", Int(2)),
    ("Item3Percentage", Int(2)),
];

const MAGIC: Fields = &[
    ("Id", Int(1)),
    ("Level", Int(1)),
    ("World", Int(1)),
    ("Padding", Int(1)),
    ("FileName", Text(32)),
    ("Item", Int(2)),
    ("Command", Int(2)),
    ("GroundMotion", Int(2)),
    ("GroundBlend", Int(2)),
    ("FinishMotion", Int(2)),
    ("FinishBlend", Int(2)),
    ("AirMotion", Int(2)),
    ("AirBlend", Int(2)),
    ("Voice", Int(1)),
    ("VoiceFinisher", Int(1)),
    ("VoiceSelf", Int(1)),
    ("Padding2", Int(1)),
];

const OBJECT: Fields = &[
    ("ObjectId", Int(4)),
    (
        "ObjectType",
        Name(&[
            "PLAYER",
            "FRIEND",
            "NPC",
            "BOSS",
            "ZAKO",
            "WEAPON",
            "E_WEAPON",
            "SP",
            "F_OBJ",
            "BTLNPC",
            "TREASURE",
            "SUBMENU",
            "L_BOSS",
            "G_OBJ",
            "MEMO",
            "RTN",
            "MINIGAME",
            "WORLDMAP",
            "PRIZEBOX",
            "SUMMON",
            "SHOP",
            "L_ZAKO",
            "MASSEFFECT",
            "E_OBJ",
            "JIGSAW",
        ]),
    ),
    ("SubType", Int(1)),
    ("DrawPriority", Int(1)),
    ("WeaponJoint", Int(1)),
    ("ModelName", Text(32)),
    ("AnimationName", Text(32)),
    ("Flags", Int(2)),
    ("ObjectTargetType", Name(&["M", "S", "L"])),
    ("Padding", Int(1)),
    ("NeoStatus", Int(2)),
    ("NeoMoveset", Int(2)),
    ("Weight", Float),
    ("SpawnLimiter", Int(1)),
    ("Page", Int(1)),
    (
        "ObjectShadowSize",
        Name(&[
            "NoShadow",
            "SmallShadow",
            "MiddleShadow",
            "LargeShadow",
            "SmallMovingShadow",
            "MiddleMovingShadow",
            "LargeMovingShadow",
        ]),
    ),
    (
        "ObjectForm",
        Name(&[
            "SoraRoxasDefault",
            "ValorForm",
            "WisdomForm",
            "LimitForm",
            "MasterForm",
            "FinalForm",
            "AntiForm",
            "LionKingSora",
            "AtlanticaSora",
            "SoraCarpet",
            "RoxasDualWield",
            "Default",
            "CubeCardForm",
        ]),
    ),
    ("SpawnObject1", Int(2)),
    ("SpawnObject2", Int(2)),
    ("SpawnObject3", Int(2)),
    ("SpawnObject4", Int(2)),
];

/// The bits of `Flags` of an object can also be written one by one.
const OBJECT_FLAGS: [&str; 8] = [
    "NoApdx",
    "Before",
    "FixColor",
    "Fly",
    "Scissoring",
    "IsPirate",
    "WallOcclusion",
    "Hift",
];

const LEVEL: Fields = &[
    ("Exp", Int(4)),
    ("Strength", Int(1)),
    ("Magic", Int(1)),
    ("Defense", Int(1)),
    ("Ap", Int(1)),
    ("SwordAbility", Int(2)),
    ("ShieldAbility", Int(2)),
    ("StaffAbility", Int(2)),
    ("Padding", Int(2)),
];

/// The forms of Sora, in the upper half of the first byte of each row.
const FORMS: [&str; 7] = [
    "Summon", "Valor", "Wisdom", "Limit", "Master", "Final", "AntiForm",
];
const FORM_BYTES: usize = 8;

/// By their number, which begins at 1.
const CHARACTERS: [(&str, u8); 15] = [
    ("Sora", 1),
    ("Donald", 2),
    ("Goofy", 3),
    ("Mickey", 4),
    ("Auron", 5),
    ("PingMulan", 6),
    ("Aladdin", 7),
    ("Sparrow", 8),
    ("Beast", 9),
    ("Jack", 10),
    ("Simba", 11),
    ("Tron", 12),
    ("Riku", 13),
    ("Roxas", 14),
    ("Ping", 15),
];
const CHARACTERS_WITH_LEVELS: usize = 13;

/// What can be changed row by row.
pub const KINDS: [&str; 13] = [
    "atkp", "bons", "cmd", "enmp", "fmlv", "item", "lvup", "magc", "objentry", "plrp", "przt",
    "sklt", "trsr",
];

/// `text` is what the mod says.
pub fn change(kind: &str, original: &[u8], text: &str) -> Result<Vec<u8>, MixError> {
    let said: Value =
        serde_saphyr::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| wrong(kind))?;
    changed(kind, original, &said).map_err(|error| match error {
        Trouble::Said => wrong(kind),
        Trouble::Original => MixError::Unexpected,
    })
}

fn wrong(kind: &str) -> MixError {
    MixError::BadTable(kind.to_owned())
}

enum Trouble {
    /// The mod is wrong.
    Said,
    /// The file of the game is not what it should be.
    Original,
}

impl From<MixError> for Trouble {
    fn from(_: MixError) -> Self {
        Self::Original
    }
}

type Outcome<T> = Result<T, Trouble>;

fn changed(kind: &str, original: &[u8], said: &Value) -> Outcome<Vec<u8>> {
    let list = |fields: Fields, keys: &[&str]| {
        let mut table = Table::read(original, 4, fields)?;
        for row in rows(said)? {
            table.set(row, keys)?;
        }
        table.write()
    };
    match kind {
        "atkp" => list(ATTACK, &["Id", "SubId", "Switch"]),
        "cmd" => list(COMMAND, &["Id"]),
        "enmp" => list(ENEMY, &["Id"]),
        "magc" => list(MAGIC, &["Id", "Level"]),
        "plrp" => list(START, &["Id", "Character"]),
        "przt" => list(PRIZE, &["Id"]),
        "sklt" => list(SKELETON, &["CharacterId"]),
        "trsr" => treasures(original, said),
        "objentry" => objects(original, said),
        "item" => items(original, said),
        "bons" => bonuses(original, said),
        "fmlv" => forms(original, said),
        "lvup" => levels(original, said),
        _ => Err(Trouble::Said),
    }
}

/// A file can be empty when the mod changes nothing in it.
fn rows(said: &Value) -> Outcome<impl Iterator<Item = &Row>> {
    let values = match said {
        Value::Null => &[],
        Value::Array(values) => values.as_slice(),
        _ => return Err(Trouble::Said),
    };
    let rows = values.iter().map(Value::as_object);
    let rows: Option<Vec<_>> = rows.collect();
    Ok(rows.ok_or(Trouble::Said)?.into_iter())
}

fn named(said: &Value) -> Outcome<Vec<(&String, &Value)>> {
    match said {
        Value::Null => Ok(Vec::new()),
        Value::Object(values) => Ok(values.iter().collect()),
        _ => Err(Trouble::Said),
    }
}

struct Table<'a> {
    fields: Fields,
    /// The number before how many rows there are, which does not change.
    version: &'a [u8],
    rows: Vec<Vec<u8>>,
    /// Some have more data at the end.
    rest: &'a [u8],
}

impl<'a> Table<'a> {
    /// `number` is the size of each of the two numbers at the start.
    fn read(bytes: &'a [u8], number: usize, fields: Fields) -> Outcome<Self> {
        let mut reader = Reader::new(bytes);
        let version = reader.take(number)?;
        let count = if number == 2 {
            u32::from(reader.u16()?)
        } else {
            reader.u32()?
        };
        let size = fields.iter().map(|(_, kind)| kind.size()).sum();
        let mut rows = Vec::new();
        for _ in 0..count {
            rows.push(reader.take(size)?.to_vec());
        }
        Ok(Self {
            fields,
            version,
            rows,
            rest: reader.rest(),
        })
    }

    fn write(&self) -> Outcome<Vec<u8>> {
        let mut bytes = self.version.to_vec();
        if self.version.len() == 2 {
            let count = u16::try_from(self.rows.len()).map_err(|_| Trouble::Said)?;
            bytes.extend(count.to_le_bytes());
        } else {
            bytes.extend(size(self.rows.len())?);
        }
        bytes.extend(self.rows.iter().flatten());
        bytes.extend(self.rest);
        Ok(bytes)
    }

    fn part<'b>(&self, row: &'b [u8], field: &str) -> &'b [u8] {
        let (start, size) = place(self.fields, field);
        &row[start..start + size]
    }

    fn find(&self, row: &[u8], keys: &[&str]) -> Option<usize> {
        let same = |other: &Vec<u8>| {
            let mut keys = keys.iter();
            keys.all(|key| self.part(other, key) == self.part(row, key))
        };
        self.rows.iter().position(same)
    }

    fn set(&mut self, said: &Row, keys: &[&str]) -> Outcome<()> {
        let row = encode(self.fields, said)?;
        match self.find(&row, keys) {
            Some(at) => self.rows[at] = row,
            None => self.rows.push(row),
        }
        Ok(())
    }
}

fn place(fields: Fields, field: &str) -> (usize, usize) {
    let mut start = 0;
    for (name, kind) in fields {
        if *name == field {
            return (start, kind.size());
        }
        start += kind.size();
    }
    (0, 0)
}

fn encode(fields: Fields, said: &Row) -> Outcome<Vec<u8>> {
    let mut row = Vec::new();
    for (name, kind) in fields {
        let start = row.len();
        row.resize(start + kind.size(), 0);
        if let Some(value) = said.get(*name).filter(|value| !value.is_null()) {
            kind.encode(value, &mut row[start..]).ok_or(Trouble::Said)?;
        }
    }
    Ok(row)
}

/// The number of a row, when it is the name of what is said about it.
fn with_number(said: &Value, field: &str, number: &str) -> Outcome<Row> {
    let mut row = said.as_object().ok_or(Trouble::Said)?.clone();
    row.entry(field).or_insert_with(|| number.into());
    Ok(row)
}

fn treasures(original: &[u8], said: &Value) -> Outcome<Vec<u8>> {
    let mut table = Table::read(original, 2, TREASURE)?;
    for (id, said) in named(said)? {
        let said = with_number(said, "Id", id)?;
        let row = encode(TREASURE, &said)?;
        let found = table.find(&row, &["Id"]);
        // Without a world, only what is inside changes.
        match found {
            Some(at) if table.part(&row, "World") == [0] => {
                let (start, size) = place(TREASURE, "ItemId");
                table.rows[at][start..start + size].copy_from_slice(&row[start..start + size]);
            }
            Some(at) => table.rows[at] = row,
            None => table.rows.push(row),
        }
    }
    table.write()
}

fn objects(original: &[u8], said: &Value) -> Outcome<Vec<u8>> {
    let mut table = Table::read(original, 4, OBJECT)?;
    for (id, said) in named(said)? {
        let mut said = with_number(said, "ObjectId", id)?;
        let mut flags = said.get("Flags").and_then(number).unwrap_or(0);
        for (bit, name) in OBJECT_FLAGS.iter().enumerate() {
            match said.get(*name).map(is_true) {
                Some(Some(true)) => flags |= 1 << bit,
                Some(Some(false)) => flags &= !(1 << bit),
                Some(None) => return Err(Trouble::Said),
                None => {}
            }
        }
        said.insert("Flags".to_owned(), flags.into());
        table.set(&said, &["ObjectId"])?;
    }
    // The game looks for them in order.
    let id = |row: &Vec<u8>| Reader::new(row).u32().unwrap_or_default();
    table.rows.sort_by_key(id);
    table.write()
}

fn is_true(value: &Value) -> Option<bool> {
    let text = value.as_str().map(str::to_lowercase);
    value
        .as_bool()
        .or_else(|| text.and_then(|text| text.parse().ok()))
}

fn items(original: &[u8], said: &Value) -> Outcome<Vec<u8>> {
    let mut items = Table::read(original, 4, ITEM)?;
    let mut stats = Table::read(items.rest, 4, ITEM_STATS)?;
    items.rest = &[];
    let part = |name: &str| said.get(name).unwrap_or(&Value::Null);
    for said in rows(part("Items"))? {
        let row = encode(ITEM, said)?;
        if let Some(at) = items.find(&row, &["Id"]) {
            items.rows[at] = row;
            continue;
        }
        let beside = |field: &str| {
            let id = said.get(field).and_then(number).filter(|id| *id != 0)?;
            let id = u16::try_from(id).ok()?.to_le_bytes();
            items.rows.iter().position(|row| row.starts_with(&id))
        };
        let at = beside("InsertBefore").or_else(|| beside("InsertAfter").map(|at| at + 1));
        items.rows.insert(at.unwrap_or(items.rows.len()), row);
    }
    for said in rows(part("Stats"))? {
        stats.set(said, &["Id"])?;
    }
    let mut bytes = items.write()?;
    bytes.extend(stats.write()?);
    Ok(bytes)
}

fn character(name: &str) -> Outcome<u8> {
    let found = CHARACTERS.iter().find(|(known, _)| *known == name);
    found.map(|(_, number)| *number).ok_or(Trouble::Said)
}

fn bonuses(original: &[u8], said: &Value) -> Outcome<Vec<u8>> {
    let mut table = Table::read(original, 4, BONUS)?;
    for (reward, characters) in named(said)? {
        for (name, said) in named(characters)? {
            let mut said = with_number(said, "RewardId", reward)?;
            said.entry("CharacterId").or_insert(character(name)?.into());
            let row = encode(BONUS, &said)?;
            let last = table.rows.iter().rposition(|other| other[0] == row[0]);
            match table.find(&row, &["RewardId", "CharacterId"]) {
                Some(at) => table.rows[at] = row,
                // With the others of the same reward.
                None => {
                    let at = last.map_or(table.rows.len(), |at| at + 1);
                    table.rows.insert(at, row);
                }
            }
        }
    }
    table.write()
}

fn forms(original: &[u8], said: &Value) -> Outcome<Vec<u8>> {
    let mut reader = Reader::new(original);
    reader.u32()?;
    let count = reader.u32()? as usize;
    let mut bytes = original.to_vec();
    let start = 8;
    let end = count
        .checked_mul(FORM_BYTES)
        .and_then(|size| size.checked_add(start));
    let body = end.and_then(|end| bytes.get_mut(start..end));
    let body = body.ok_or(Trouble::Original)?;
    for (form, levels) in named(said)? {
        let known = FORMS
            .iter()
            .position(|name| name.eq_ignore_ascii_case(form));
        let form = known.or_else(|| form.parse().ok()).ok_or(Trouble::Said)?;
        for said in rows(levels)? {
            let said_number = |field: &str| match said.get(field) {
                Some(value) => number(value).ok_or(Trouble::Said),
                None => Ok(0),
            };
            let level = usize::try_from(said_number("FormLevel")?).map_err(|_| Trouble::Said)?;
            // The levels of a form are its rows, in order.
            let mut rows = body
                .as_chunks_mut::<FORM_BYTES>()
                .0
                .iter_mut()
                .filter(|row| usize::from(row[0] >> 4) == form);
            let row = level.checked_sub(1).and_then(|level| rows.nth(level));
            let row = row.ok_or(Trouble::Said)?;
            put(&mut row[1..2], said_number("GrowthAbilityLevel")?).ok_or(Trouble::Said)?;
            put(&mut row[2..4], said_number("Ability")?).ok_or(Trouble::Said)?;
            put(&mut row[4..8], said_number("Experience")?).ok_or(Trouble::Said)?;
        }
    }
    Ok(bytes)
}

/// The levels of each character, after a list of where each one begins.
fn levels(original: &[u8], said: &Value) -> Outcome<Vec<u8>> {
    const OFFSETS: usize = 14;
    let mut reader = Reader::new(original);
    let head = reader.take(8)?;
    reader.take(OFFSETS * 4)?;
    let level_bytes = LEVEL.iter().map(|(_, kind)| kind.size()).sum::<usize>();
    let mut characters = Vec::new();
    for _ in 0..CHARACTERS_WITH_LEVELS {
        let mut levels = Vec::new();
        for _ in 0..reader.u32()? {
            levels.push(reader.take(level_bytes)?.to_vec());
        }
        characters.push(levels);
    }
    let rest = reader.rest();
    for (name, said) in named(said)? {
        let index = usize::from(character(name)?) - 1;
        let levels = characters.get_mut(index).ok_or(Trouble::Said)?;
        for (level, said) in named(said)? {
            let level: usize = level.parse().map_err(|_| Trouble::Said)?;
            // The game has 99.
            if !(1..=99).contains(&level) {
                return Err(Trouble::Said);
            }
            if levels.len() < level {
                levels.resize(level, vec![0; level_bytes]);
            }
            levels[level - 1] = encode(LEVEL, said.as_object().ok_or(Trouble::Said)?)?;
        }
    }
    let mut offsets = vec![0; 4];
    let mut body = Vec::new();
    for levels in &characters {
        offsets.extend(size((8 + OFFSETS * 4 + body.len()) / 4)?);
        body.extend(size(levels.len())?);
        body.extend(levels.iter().flatten());
    }
    Ok([head, &offsets, &body, rest].concat())
}
