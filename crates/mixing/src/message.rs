//! The texts of Kingdom Hearts II, each one with a number.

use std::collections::BTreeMap;

use crate::MixError;
use crate::bytes::{Reader, size};
use crate::characters::{CHARACTERS, ICONS, SYMBOLS};

const MAGIC: u32 = 1;
const END: u8 = 0;
const TABULATION: u8 = 0x73;
/// Japanese and Turkish are written with other characters.
const OTHER_CHARACTERS: [&str; 3] = ["jp", "je", "tr"];

/// Each order inside a text, with its code and how many bytes follow it.
const ORDERS: [(&str, u8, usize); 30] = [
    ("end", 0x00, 0),
    ("reset", 0x03, 0),
    ("theme", 0x04, 1),
    ("unk05", 0x05, 6),
    ("unk06", 0x06, 1),
    ("color", 0x07, 4),
    ("unk08", 0x08, 3),
    ("icon", 0x09, 1),
    ("scale", 0x0a, 1),
    ("width", 0x0b, 1),
    ("linespacing", 0x0c, 1),
    ("unk0d", 0x0d, 0),
    ("unk0e", 0x0e, 1),
    ("unk0f", 0x0f, 5),
    ("clear", 0x10, 0),
    ("position", 0x11, 4),
    ("unk12", 0x12, 2),
    ("unk13", 0x13, 4),
    ("delay", 0x14, 2),
    ("chardelay", 0x15, 2),
    ("unk16", 0x16, 1),
    ("delayandfade", 0x17, 2),
    ("unk18", 0x18, 2),
    ("t2", 0x19, 1),
    ("t3", 0x1a, 1),
    ("t4", 0x1b, 1),
    ("t5", 0x1c, 1),
    ("t6", 0x1d, 1),
    ("t7", 0x1e, 1),
    ("t8", 0x1f, 1),
];

pub type Messages = BTreeMap<u32, Vec<u8>>;

pub fn knows(language: &str) -> bool {
    !language.is_empty() && !OTHER_CHARACTERS.contains(&language)
}

pub fn read(bytes: &[u8]) -> Result<Messages, MixError> {
    let mut reader = Reader::new(bytes);
    if reader.u32()? != MAGIC {
        return Err(MixError::Unexpected);
    }
    let count = reader.u32()?;
    let mut messages = Messages::new();
    for _ in 0..count {
        let (id, offset) = (reader.u32()?, reader.u32()?);
        let text = Reader::at(bytes, offset)?.rest();
        // The game finds the first one.
        messages.entry(id).or_insert(text[..length(text)?].to_vec());
    }
    Ok(messages)
}

fn length(text: &[u8]) -> Result<usize, MixError> {
    let mut at = 0;
    loop {
        let code = *text.get(at).ok_or(MixError::Unexpected)?;
        let order = ORDERS.iter().find(|(_, known, _)| *known == code);
        at += 1 + order.map_or(0, |(.., follow)| *follow);
        if code == END {
            return Ok(at);
        }
    }
}

/// A text that is the end of another one is not repeated, as in the files of the game.
pub fn write(messages: &Messages) -> Result<Vec<u8>, MixError> {
    let backwards = |text: &[u8]| text.iter().rev().copied().collect::<Vec<_>>();
    let mut order: Vec<_> = messages
        .iter()
        .map(|(id, text)| (backwards(text), *id))
        .collect();
    // Each one is right before those that end like it.
    order.sort();
    let mut inside = BTreeMap::new();
    for (index, (text, id)) in order.iter().enumerate().rev() {
        if let Some((longer, other)) = order.get(index + 1)
            && longer.starts_with(text)
        {
            let (owner, skipped) = inside.get(other).copied().unwrap_or((*other, 0));
            inside.insert(*id, (owner, skipped + longer.len() - text.len()));
        }
    }
    let mut body: Vec<u8> = Vec::new();
    let mut places = BTreeMap::new();
    let start = 8 + messages.len() * 8;
    for (id, text) in messages {
        if !inside.contains_key(id) {
            places.insert(*id, start + body.len());
            body.extend(text);
        }
    }
    let mut bytes = MAGIC.to_le_bytes().to_vec();
    bytes.extend(size(messages.len())?);
    for id in messages.keys() {
        let (owner, skipped) = inside.get(id).copied().unwrap_or((*id, 0));
        let place = places.get(&owner).ok_or(MixError::Unexpected)?;
        bytes.extend(id.to_le_bytes());
        bytes.extend(size(place + skipped)?);
    }
    bytes.extend(body);
    Ok(bytes)
}

/// From how OpenKH writes a text: `{:order values}` and `{symbol}` between the letters.
pub fn encode(text: &str) -> Result<Vec<u8>, MixError> {
    let wrong = || MixError::BadText(text.chars().take(60).collect());
    let mut bytes = Vec::new();
    let mut left = text;
    while let Some(letter) = left.chars().next() {
        left = &left[letter.len_utf8()..];
        match letter {
            '\r' => {}
            '\t' => bytes.push(TABULATION),
            '{' => {
                let (inside, after) = left.split_once('}').ok_or_else(wrong)?;
                left = after;
                match inside.strip_prefix(':') {
                    Some(order) => bytes.extend(encode_order(order).ok_or_else(wrong)?),
                    None => bytes.push(code(&SYMBOLS, inside).ok_or_else(wrong)?),
                }
            }
            letter => {
                let known = CHARACTERS.iter().find(|(known, _)| *known == letter);
                bytes.push(known.ok_or_else(wrong)?.1);
            }
        }
    }
    bytes.push(END);
    Ok(bytes)
}

fn encode_order(order: &str) -> Option<Vec<u8>> {
    let (name, values) = order.split_once(' ').unwrap_or((order, ""));
    let values = values.trim();
    let numbers = || {
        let numbers = values.split_whitespace();
        let numbers = numbers.map(|value| u8::from_str_radix(value, 16).ok());
        numbers.collect::<Option<Vec<_>>>()
    };
    match name {
        "tabulation" => return Some(vec![TABULATION]),
        "unk" => return numbers(),
        _ => {}
    }
    let (_, code_of, follow) = ORDERS.iter().find(|(known, ..)| *known == name)?;
    let data = match name {
        "color" => {
            let digits = values.trim_start_matches('#');
            let pair = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
            [0, 2, 4, 6]
                .map(pair)
                .into_iter()
                .collect::<Option<Vec<_>>>()?
        }
        "icon" => vec![code(&ICONS, values)?],
        "scale" | "width" => vec![values.parse().ok()?],
        "position" => {
            let mut numbers = values
                .split(',')
                .map(|value| value.trim().parse::<i16>().unwrap_or(0));
            let mut next = || numbers.next().unwrap_or(0).to_le_bytes();
            [next(), next()].concat()
        }
        "unk0d" | "clear" => Vec::new(),
        _ => numbers()?,
    };
    let mut bytes = vec![*code_of];
    bytes.extend(data.get(..*follow)?);
    Some(bytes)
}

fn code(table: &[(&str, u8)], name: &str) -> Option<u8> {
    let found = table.iter().find(|(known, _)| *known == name);
    found.map(|(_, code)| *code)
}
