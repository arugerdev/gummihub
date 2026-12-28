//! Finds the original files of a game in its packages, without changing them. Each package has
//! an index next to it. The format is the one that OpenKH describes.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::PathBuf;

use flate2::read::ZlibDecoder;
use md5::{Digest, Md5};

const ENTRY_BYTES: usize = 0x20;
const HEADER_BYTES: usize = 0x10;
/// Of each better image that goes with the file.
const REMASTERED_BYTES: i64 = 0x30;
const MASKED_BYTES: usize = 0x100;
/// Far more than any file that a mod changes by parts.
const MAX_BYTES: u64 = 512 * 1024 * 1024;

type Name = [u8; 16];

/// The index is only read when something is looked for.
#[derive(Debug, Default)]
pub struct Originals {
    indexes: Vec<PathBuf>,
    places: OnceCell<HashMap<Name, (usize, u64)>>,
}

impl Originals {
    /// `indexes` are the `.hed` files of the game.
    pub fn new(indexes: Vec<PathBuf>) -> Self {
        Self {
            indexes,
            places: OnceCell::new(),
        }
    }

    /// `name` is written as the game does, with `/` and its capital letters.
    pub fn find(&self, name: &str) -> io::Result<Option<Vec<u8>>> {
        let places = match self.places.get() {
            Some(places) => places,
            None => {
                let read = self.read_indexes()?;
                self.places.get_or_init(|| read)
            }
        };
        let key: Name = Md5::digest(name.replace('\\', "/")).into();
        let Some((index, offset)) = places.get(&key) else {
            return Ok(None);
        };
        read_at(&self.indexes[*index].with_extension("pkg"), *offset).map(Some)
    }

    fn read_indexes(&self) -> io::Result<HashMap<Name, (usize, u64)>> {
        let mut places = HashMap::new();
        for (index, path) in self.indexes.iter().enumerate() {
            let bytes = fs::read(path)?;
            for entry in bytes.as_chunks::<ENTRY_BYTES>().0 {
                let (Some(name), Some(offset)) =
                    (entry.first_chunk::<16>(), entry[16..].first_chunk::<8>())
                else {
                    continue;
                };
                places
                    .entry(*name)
                    .or_insert((index, u64::from_le_bytes(*offset)));
            }
        }
        Ok(places)
    }
}

fn read_at(package: &PathBuf, offset: u64) -> io::Result<Vec<u8>> {
    let mut file = File::open(package)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut header = [0; HEADER_BYTES];
    file.read_exact(&mut header)?;
    let number = |at: usize| {
        let bytes = [header[at], header[at + 1], header[at + 2], header[at + 3]];
        i32::from_le_bytes(bytes)
    };
    // -1 is not compressed, and -2 is not masked either.
    let (size, remastered, packed) = (number(0), number(4), number(8));
    file.seek(SeekFrom::Current(i64::from(remastered) * REMASTERED_BYTES))?;
    let size = u64::try_from(size).map_err(|_| damaged())?;
    let stored = u64::try_from(packed).unwrap_or(size);
    if size > MAX_BYTES || stored > MAX_BYTES {
        return Err(damaged());
    }
    let mut bytes = Vec::new();
    file.take(stored).read_to_end(&mut bytes)?;
    if bytes.len() as u64 != stored {
        return Err(damaged());
    }
    if packed > -2 {
        let mask = mask(&header);
        for (index, byte) in bytes.iter_mut().take(MASKED_BYTES).enumerate() {
            *byte ^= mask[index % mask.len()];
        }
    }
    if packed >= 0 {
        let mut whole = Vec::new();
        ZlibDecoder::new(bytes.as_slice())
            .take(size + 1)
            .read_to_end(&mut whole)?;
        bytes = whole;
    }
    if bytes.len() as u64 == size {
        Ok(bytes)
    } else {
        Err(damaged())
    }
}

fn damaged() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "the package is damaged")
}

/// The start of each file is combined with this, which comes from its own header.
fn mask(header: &[u8; HEADER_BYTES]) -> [u8; HEADER_BYTES] {
    let mut round = *header;
    for (index, byte) in round.iter_mut().enumerate() {
        if *byte == 0 {
            *byte = index as u8;
        }
    }
    let mut mask = round;
    for constant in ROUNDS {
        let last = [round[13], round[14], round[15], round[12]];
        let mut carried = last.map(|byte| SUBSTITUTES[usize::from(byte)]);
        carried[0] ^= constant;
        for index in 0..HEADER_BYTES {
            let previous = if index < 4 {
                carried[index]
            } else {
                round[index - 4]
            };
            round[index] ^= previous;
            mask[index] ^= round[index];
        }
    }
    mask
}

const ROUNDS: [u8; 10] = [0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

#[rustfmt::skip]
const SUBSTITUTES: [u8; 256] = [
    0x7e, 0x88, 0x97, 0x55, 0x0b, 0x06, 0xf1, 0x08, 0xeb, 0xbb, 0x14, 0x1c,
    0xd8, 0x7a, 0xec, 0x41, 0x34, 0xb2, 0xa3, 0x46, 0xef, 0x6b, 0xfe, 0xe1,
    0xcf, 0x53, 0xa5, 0x05, 0x12, 0xd2, 0x8e, 0x52, 0x4a, 0x80, 0xe9, 0x81,
    0xb0, 0xf0, 0xb4, 0x9c, 0xff, 0x0f, 0x15, 0x13, 0xda, 0x73, 0x4e, 0x77,
    0xbe, 0xd7, 0x30, 0xe5, 0xf6, 0x5a, 0x11, 0x37, 0x67, 0xbc, 0x83, 0x6f,
    0x27, 0x76, 0xd0, 0xcd, 0x69, 0x0d, 0x2e, 0x51, 0x42, 0x90, 0xb8, 0xb6,
    0x4c, 0xad, 0xce, 0x5b, 0x1a, 0x1f, 0xf5, 0xaf, 0x01, 0xf8, 0x5e, 0x3a,
    0x6e, 0x68, 0x8b, 0xe8, 0x9f, 0xc9, 0xd9, 0x26, 0x92, 0x29, 0xc8, 0x33,
    0x98, 0x32, 0x54, 0xd4, 0x44, 0x25, 0x66, 0xac, 0x5f, 0x99, 0x21, 0xe4,
    0x8f, 0x1d, 0xc2, 0xd5, 0xa4, 0x62, 0xf9, 0x02, 0x61, 0xde, 0x59, 0xe7,
    0x07, 0x9a, 0xfa, 0x2f, 0x95, 0x3f, 0x86, 0xd3, 0x78, 0xa7, 0x75, 0xed,
    0xd6, 0x2d, 0x64, 0x87, 0xbd, 0xc7, 0xc1, 0xaa, 0xf2, 0x8c, 0x17, 0xcb,
    0x31, 0x8a, 0xc3, 0xcc, 0x04, 0xee, 0x6a, 0xab, 0x5c, 0x22, 0x70, 0xca,
    0x9e, 0x71, 0x6d, 0x85, 0x45, 0x5d, 0xb9, 0xa9, 0xa6, 0x10, 0x47, 0xfb,
    0x82, 0x7d, 0x84, 0x7b, 0xc6, 0xe2, 0x38, 0xfc, 0x2b, 0x0e, 0x20, 0x9d,
    0xc5, 0xf3, 0x39, 0xa8, 0xa0, 0x65, 0x58, 0x43, 0x7c, 0xe3, 0x36, 0x18,
    0x72, 0x49, 0x79, 0xae, 0xd1, 0x74, 0x40, 0xc4, 0x91, 0x4f, 0x24, 0x63,
    0xbf, 0xba, 0x23, 0x96, 0x50, 0xb3, 0x57, 0xdf, 0x1e, 0x03, 0x48, 0x7f,
    0x35, 0x4d, 0x3e, 0xe6, 0xa1, 0xdd, 0x09, 0x3c, 0x3d, 0x3b, 0x56, 0x8d,
    0x93, 0x2a, 0x9b, 0x4b, 0x0c, 0x28, 0xb1, 0xe0, 0x60, 0x89, 0x19, 0xdb,
    0x2c, 0xf7, 0x6c, 0xb5, 0x1b, 0x94, 0xc0, 0xdc, 0xea, 0xb7, 0x0a, 0xf4,
    0x16, 0xfd, 0xa2, 0x00,
];

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::io::Write;

    use flate2::{Compression, write::ZlibEncoder};

    use super::*;

    /// As the game keeps it, with a better image that is not wanted.
    fn packed(data: &[u8], packing: i32) -> Vec<u8> {
        let mut stored = data.to_vec();
        let mut kind = packing;
        if packing >= 0 {
            let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
            encoder.write_all(data).unwrap();
            stored = encoder.finish().unwrap();
            kind = stored.len() as i32;
        }
        let numbers = [data.len() as i32, 1, kind, 1_717_521_849];
        let header: Vec<u8> = numbers.iter().flat_map(|n| n.to_le_bytes()).collect();
        let header: [u8; HEADER_BYTES] = header.try_into().unwrap();
        if packing > -2 {
            let mask = mask(&header);
            for (index, byte) in stored.iter_mut().take(MASKED_BYTES).enumerate() {
                *byte ^= mask[index % 16];
            }
        }
        [header.as_slice(), &[0xee; 0x30], &stored].concat()
    }

    #[test]
    fn the_originals_come_out_of_their_packages() {
        let dir = tempfile::tempdir().unwrap();
        let data: Vec<u8> = (0..2000u32).map(|n| (n / 7) as u8).collect();
        let (mut index, mut package) = (Vec::new(), Vec::new());
        for (name, packing) in [("a/One.bin", 0), ("two.bin", -1), ("three.bin", -2)] {
            index.extend(Md5::digest(name));
            index.extend((package.len() as u64).to_le_bytes());
            index.extend([0; 8]);
            package.extend(packed(&data, packing));
        }
        index.extend(Md5::digest("cut.bin"));
        index.extend((package.len() as u64).to_le_bytes());
        index.extend([0; 8]);
        package.extend(&packed(&data, -2)[..100]);
        let path = dir.path().join("kh2_first.hed");
        fs::write(&path, index).unwrap();
        fs::write(path.with_extension("pkg"), package).unwrap();

        let originals = Originals::new(vec![path]);
        for name in [r"a\One.bin", "two.bin", "three.bin"] {
            assert_eq!(originals.find(name).unwrap().unwrap(), data, "{name}");
        }
        assert_eq!(originals.find("other.bin").unwrap(), None);
        assert!(originals.find("cut.bin").is_err());
        assert_eq!(Originals::default().find("two.bin").unwrap(), None);
    }

    /// Checked with the packages of the game.
    #[test]
    fn the_mask_comes_from_the_header() {
        let header = [
            0x70, 0xaa, 0x01, 0, 0, 0, 0, 0, 0xb0, 0x62, 0, 0, 0xb9, 0x4d, 0x5f, 0x66,
        ];
        let mask = mask(&header);
        assert_eq!(mask[..8], [152, 229, 255, 182, 191, 122, 160, 179]);
        assert_eq!(mask[8..], [19, 251, 37, 198, 147, 77, 4, 105]);
    }
}
