//! Minimal reader for the text KeyValues format used by Steam (`.vdf` and `.acf`).

use std::iter::Peekable;
use std::str::Chars;

const MAX_DEPTH: usize = 32;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum VdfError {
    #[error("unexpected end of file")]
    UnexpectedEnd,
    #[error("unexpected closing brace")]
    UnexpectedBrace,
    #[error("a block has no name")]
    UnnamedBlock,
    #[error("blocks are nested too deeply")]
    TooDeep,
}

#[derive(Debug, Default)]
pub struct Table(Vec<(String, Value)>);

#[derive(Debug)]
enum Value {
    Text(String),
    Table(Table),
}

enum Token {
    Text(String),
    Open,
    Close,
}

impl Table {
    pub fn parse(source: &str) -> Result<Self, VdfError> {
        let source = source.strip_prefix('\u{feff}').unwrap_or(source);
        parse_block(&mut source.chars().peekable(), 0)
    }

    pub fn text(&self, key: &str) -> Option<&str> {
        self.0.iter().find_map(|(name, value)| match value {
            Value::Text(text) if name.eq_ignore_ascii_case(key) => Some(text.as_str()),
            _ => None,
        })
    }

    pub fn table(&self, key: &str) -> Option<&Table> {
        self.tables()
            .find_map(|(name, table)| name.eq_ignore_ascii_case(key).then_some(table))
    }

    pub fn tables(&self) -> impl Iterator<Item = (&str, &Table)> {
        self.0.iter().filter_map(|(name, value)| match value {
            Value::Table(table) => Some((name.as_str(), table)),
            Value::Text(_) => None,
        })
    }
}

fn parse_block(chars: &mut Peekable<Chars<'_>>, depth: usize) -> Result<Table, VdfError> {
    if depth > MAX_DEPTH {
        return Err(VdfError::TooDeep);
    }
    let mut entries = Vec::new();
    loop {
        let key = match next_token(chars)? {
            Some(Token::Text(key)) => key,
            Some(Token::Open) => return Err(VdfError::UnnamedBlock),
            Some(Token::Close) if depth > 0 => return Ok(Table(entries)),
            Some(Token::Close) => return Err(VdfError::UnexpectedBrace),
            None if depth == 0 => return Ok(Table(entries)),
            None => return Err(VdfError::UnexpectedEnd),
        };
        let value = match next_token(chars)? {
            Some(Token::Text(text)) => Value::Text(text),
            Some(Token::Open) => Value::Table(parse_block(chars, depth + 1)?),
            Some(Token::Close) => return Err(VdfError::UnexpectedBrace),
            None => return Err(VdfError::UnexpectedEnd),
        };
        entries.push((key, value));
    }
}

fn next_token(chars: &mut Peekable<Chars<'_>>) -> Result<Option<Token>, VdfError> {
    loop {
        match chars.next() {
            None => return Ok(None),
            Some(c) if c.is_whitespace() => {}
            Some('/') if chars.peek() == Some(&'/') => {
                chars.by_ref().find(|c| *c == '\n');
            }
            Some('{') => return Ok(Some(Token::Open)),
            Some('}') => return Ok(Some(Token::Close)),
            Some('"') => return quoted(chars).map(|text| Some(Token::Text(text))),
            Some(first) => {
                let mut text = String::from(first);
                while let Some(c) =
                    chars.next_if(|c| !c.is_whitespace() && !matches!(c, '{' | '}' | '"'))
                {
                    text.push(c);
                }
                return Ok(Some(Token::Text(text)));
            }
        }
    }
}

fn quoted(chars: &mut Peekable<Chars<'_>>) -> Result<String, VdfError> {
    let mut text = String::new();
    loop {
        match chars.next().ok_or(VdfError::UnexpectedEnd)? {
            '"' => return Ok(text),
            '\\' => match chars.next().ok_or(VdfError::UnexpectedEnd)? {
                'n' => text.push('\n'),
                't' => text.push('\t'),
                escaped @ ('\\' | '"') => text.push(escaped),
                other => text.extend(['\\', other]),
            },
            c => text.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_nested_blocks_comments_and_escapes() {
        let table = Table::parse(
            "// header\n\"Root\"\n{\n \"path\" \"D:\\\\SteamLibrary\"\n bare 7\n \"child\" { \"a\" \"\" }\n}\n",
        )
        .unwrap();
        let root = table.table("root").unwrap();
        assert_eq!(root.text("PATH"), Some("D:\\SteamLibrary"));
        assert_eq!(root.text("bare"), Some("7"));
        assert_eq!(root.table("child").unwrap().text("a"), Some(""));
    }

    #[test]
    fn rejects_malformed_or_hostile_input() {
        let parse = |source: &str| Table::parse(source).unwrap_err();
        assert_eq!(parse("\"a\" {"), VdfError::UnexpectedEnd);
        assert_eq!(parse("\"a\" \"b"), VdfError::UnexpectedEnd);
        assert_eq!(parse("}"), VdfError::UnexpectedBrace);
        assert_eq!(parse("{ }"), VdfError::UnnamedBlock);
        assert_eq!(parse(&"\"a\" {".repeat(100_000)), VdfError::TooDeep);
    }
}
