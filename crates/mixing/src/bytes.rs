//! Reading and writing numbers as the games keep them.

use crate::MixError;

pub struct Reader<'a> {
    left: &'a [u8],
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { left: bytes }
    }

    pub fn at(bytes: &'a [u8], offset: u32) -> Result<Self, MixError> {
        let left = bytes.get(offset as usize..).ok_or(MixError::Unexpected)?;
        Ok(Self { left })
    }

    pub fn take(&mut self, count: usize) -> Result<&'a [u8], MixError> {
        let (taken, left) = self
            .left
            .split_at_checked(count)
            .ok_or(MixError::Unexpected)?;
        self.left = left;
        Ok(taken)
    }

    pub fn array<const N: usize>(&mut self) -> Result<[u8; N], MixError> {
        let (taken, left) = self
            .left
            .split_first_chunk::<N>()
            .ok_or(MixError::Unexpected)?;
        self.left = left;
        Ok(*taken)
    }

    pub fn u16(&mut self) -> Result<u16, MixError> {
        self.array().map(u16::from_le_bytes)
    }

    pub fn u32(&mut self) -> Result<u32, MixError> {
        self.array().map(u32::from_le_bytes)
    }

    pub fn rest(self) -> &'a [u8] {
        self.left
    }
}

/// `start` is what goes before `bytes` in the file.
pub fn align(bytes: &mut Vec<u8>, start: usize, to: usize) {
    let end = (start + bytes.len()).next_multiple_of(to);
    bytes.resize(end - start, 0);
}

pub fn size(value: usize) -> Result<[u8; 4], MixError> {
    let value = u32::try_from(value).map_err(|_| MixError::Unexpected)?;
    Ok(value.to_le_bytes())
}
