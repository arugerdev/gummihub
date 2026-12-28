//! The files of Kingdom Hearts II that hold others inside, each one with a name and a kind.

use std::collections::HashMap;

use crate::MixError;
use crate::bytes::{Reader, align};

const MAGIC: &[u8; 4] = b"BAR\x01";
const HEADER_BYTES: usize = 0x10;
const ENTRY_BYTES: usize = 0x10;

/// The kinds by their number. Those without a name only have the number.
const KINDS: [&str; 49] = [
    "Dummy",
    "Binary",
    "List",
    "Bdx",
    "Model",
    "DrawOctalTree",
    "CollisionOctalTree",
    "ModelTexture",
    "Dpx",
    "Motion",
    "Tim2",
    "CameraOctalTree",
    "AreaDataSpawn",
    "AreaDataScript",
    "FogColor",
    "ColorOctalTree",
    "MotionTriggers",
    "Anb",
    "Pax",
    "MapCollision2",
    "Motionset",
    "BgObjPlacement",
    "Event",
    "ModelCollision",
    "Imgd",
    "Seqd",
    "",
    "",
    "Layout",
    "Imgz",
    "AnimationMap",
    "Seb",
    "Wd",
    "Unknown33",
    "IopVoice",
    "",
    "RawBitmap",
    "MemoryCard",
    "WrappedCollisionData",
    "Unknown39",
    "Unknown40",
    "Unknown41",
    "Minigame",
    "JimiData",
    "Progress",
    "Synthesis",
    "BarUnknown",
    "Vibration",
    "Vag",
];

pub fn kind(name: &str) -> Option<u16> {
    let known = |kind: &&str| !kind.is_empty() && kind.eq_ignore_ascii_case(name);
    let found = KINDS
        .iter()
        .position(known)
        .and_then(|at| at.try_into().ok());
    found.or_else(|| name.parse().ok())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub kind: u16,
    pub index: u16,
    pub name: [u8; 4],
    pub data: Vec<u8>,
    /// The earlier entry whose data it uses.
    pub shared: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Bar {
    pub motionset: u32,
    pub entries: Vec<Entry>,
}

pub fn name_of(text: &str) -> [u8; 4] {
    let mut name = [0; 4];
    for (to, from) in name.iter_mut().zip(text.bytes()) {
        *to = from;
    }
    name
}

impl Bar {
    pub fn is_one(bytes: &[u8]) -> bool {
        bytes.starts_with(MAGIC)
    }

    pub fn read(bytes: &[u8]) -> Result<Self, MixError> {
        let mut reader = Reader::new(bytes);
        if reader.array::<4>()? != *MAGIC {
            return Err(MixError::Unexpected);
        }
        let count = reader.u32()?;
        reader.u32()?;
        let motionset = reader.u32()?;
        let mut entries: Vec<Entry> = Vec::new();
        let mut places = HashMap::new();
        for at in 0..count {
            let (kind, index) = (reader.u16()?, reader.u16()?);
            let name = reader.array()?;
            let (offset, size) = (reader.u32()?, reader.u32()?);
            let data = if offset == u32::MAX {
                &[]
            } else {
                Reader::at(bytes, offset)?.take(size as usize)?
            };
            let first = *places.entry((offset, size)).or_insert(at as usize);
            entries.push(Entry {
                kind,
                index,
                name,
                data: data.to_vec(),
                shared: (first < entries.len() && size > 0).then_some(first),
            });
        }
        Ok(Self { motionset, entries })
    }

    /// Those that used the data of this entry get the new one too.
    pub fn put(&mut self, at: usize, data: Vec<u8>) {
        for entry in &mut self.entries {
            if entry.shared == Some(at) {
                entry.data.clone_from(&data);
            }
        }
        if let Some(entry) = self.entries.get_mut(at) {
            entry.data = data;
            entry.shared = None;
        }
    }

    pub fn write(&self) -> Result<Vec<u8>, MixError> {
        let mut places: Vec<(usize, usize)> = Vec::new();
        let mut index = Vec::new();
        let start = HEADER_BYTES + self.entries.len() * ENTRY_BYTES;
        let mut body = Vec::new();
        for entry in &self.entries {
            let place = match entry.shared.and_then(|other| places.get(other)) {
                Some(place) => *place,
                None => {
                    align(&mut body, start, alignment(entry));
                    let place = (start + body.len(), entry.data.len());
                    body.extend(&entry.data);
                    place
                }
            };
            places.push(place);
            index.extend(entry.kind.to_le_bytes());
            index.extend(entry.index.to_le_bytes());
            index.extend(entry.name);
            index.extend(crate::bytes::size(place.0)?);
            index.extend(crate::bytes::size(place.1)?);
        }
        let mut bytes = MAGIC.to_vec();
        bytes.extend(crate::bytes::size(self.entries.len())?);
        bytes.extend(0u32.to_le_bytes());
        bytes.extend(self.motionset.to_le_bytes());
        bytes.extend(index);
        bytes.extend(body);
        align(&mut bytes, 0, ENTRY_BYTES);
        Ok(bytes)
    }
}

/// The game reads some kinds straight into its memory, so they have to begin at a multiple of
/// this.
fn alignment(entry: &Entry) -> usize {
    match entry.kind {
        7 | 36 => 0x80,
        10 | 31 | 32 | 34 | 37 => 0x40,
        4 | 6 | 9 | 11 | 15 | 17..=20 | 24 | 25 | 28..=30 | 38 | 39 | 42 | 44 | 46 | 48 => 0x10,
        _ if Bar::is_one(&entry.data) => 0x80,
        _ => 4,
    }
}
