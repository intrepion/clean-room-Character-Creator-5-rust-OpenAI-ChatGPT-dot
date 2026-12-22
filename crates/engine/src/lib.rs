//! Deterministic, bounded character editing without graphics, I/O, or clocks.
use std::collections::VecDeque;
use std::fmt;

const MAGIC: &[u8; 8] = b"FWRIGHT1";
pub const HISTORY_LIMIT: usize = 128;
pub const PROJECT_BYTES: usize = 8 + 12 * 2 + 4 + 8;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Morph {
    Height,
    ShoulderWidth,
    WaistWidth,
    HipWidth,
    HeadWidth,
    JawWidth,
    NoseWidth,
    EyeSpacing,
    BrowHeight,
    ChinDepth,
    BodyMass,
    LegLength,
}
impl Morph {
    pub const ALL: [Self; 12] = [
        Self::Height,
        Self::ShoulderWidth,
        Self::WaistWidth,
        Self::HipWidth,
        Self::HeadWidth,
        Self::JawWidth,
        Self::NoseWidth,
        Self::EyeSpacing,
        Self::BrowHeight,
        Self::ChinDepth,
        Self::BodyMass,
        Self::LegLength,
    ];
}
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Appearance {
    Skin,
    Eyes,
    Hair,
    Outfit,
}
impl Appearance {
    pub const ALL: [Self; 4] = [Self::Skin, Self::Eyes, Self::Hair, Self::Outfit];
    pub const fn count(self) -> u8 {
        match self {
            Self::Skin => 8,
            Self::Eyes => 6,
            Self::Hair => 4,
            Self::Outfit => 3,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    SetMorph(Morph, i16),
    SetAppearance(Appearance, u8),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    OutOfRange,
    InvalidFile,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange => f.write_str("value outside the supported range"),
            Self::InvalidFile => f.write_str("invalid or unsupported project"),
        }
    }
}
impl std::error::Error for Error {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Character {
    morphs: [i16; 12],
    appearance: [u8; 4],
}
impl Character {
    pub fn morph(&self, morph: Morph) -> i16 {
        self.morphs[morph as usize]
    }
    pub fn appearance(&self, kind: Appearance) -> u8 {
        self.appearance[kind as usize]
    }
    fn edit(&mut self, command: Command) -> Result<bool, Error> {
        match command {
            Command::SetMorph(morph, value) => {
                if !(-1000..=1000).contains(&value) {
                    return Err(Error::OutOfRange);
                }
                let field = &mut self.morphs[morph as usize];
                Ok(std::mem::replace(field, value) != value)
            }
            Command::SetAppearance(kind, value) => {
                if value >= kind.count() {
                    return Err(Error::OutOfRange);
                }
                let field = &mut self.appearance[kind as usize];
                Ok(std::mem::replace(field, value) != value)
            }
        }
    }
    pub fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(PROJECT_BYTES);
        bytes.extend_from_slice(MAGIC);
        for morph in self.morphs {
            bytes.extend_from_slice(&morph.to_le_bytes());
        }
        bytes.extend_from_slice(&self.appearance);
        bytes.extend_from_slice(&fingerprint_bytes(&bytes).to_le_bytes());
        bytes
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() != PROJECT_BYTES || &bytes[..8] != MAGIC {
            return Err(Error::InvalidFile);
        }
        if bytes[36..] != fingerprint_bytes(&bytes[..36]).to_le_bytes() {
            return Err(Error::InvalidFile);
        }
        let mut character = Self::default();
        for (morph, pair) in Morph::ALL.iter().zip(bytes[8..32].as_chunks::<2>().0) {
            character
                .edit(Command::SetMorph(
                    *morph,
                    i16::from_le_bytes([pair[0], pair[1]]),
                ))
                .map_err(|_| Error::InvalidFile)?;
        }
        for (kind, value) in Appearance::ALL.iter().zip(&bytes[32..36]) {
            character
                .edit(Command::SetAppearance(*kind, *value))
                .map_err(|_| Error::InvalidFile)?;
        }
        Ok(character)
    }
    /// FNV-1a over canonical payload (diagnostic only, not a security hash).
    pub fn fingerprint(&self) -> u64 {
        let mut hash = FNV_OFFSET;
        for byte in MAGIC
            .iter()
            .copied()
            .chain(self.morphs.iter().flat_map(|m| m.to_le_bytes()))
            .chain(self.appearance)
        {
            hash = fnv_step(hash, byte);
        }
        hash
    }
}
const FNV_OFFSET: u64 = 0xcbf29ce484222325;
fn fnv_step(hash: u64, byte: u8) -> u64 {
    (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
}
fn fingerprint_bytes(bytes: &[u8]) -> u64 {
    bytes.iter().copied().fold(FNV_OFFSET, fnv_step)
}

#[derive(Debug, Default)]
pub struct Editor {
    character: Character,
    undo: VecDeque<Character>,
    redo: Vec<Character>,
}
impl Editor {
    pub fn new(character: Character) -> Self {
        Self {
            character,
            ..Self::default()
        }
    }
    pub fn character(&self) -> &Character {
        &self.character
    }
    pub fn apply(&mut self, command: Command) -> Result<bool, Error> {
        let previous = self.character.clone();
        if !self.character.edit(command)? {
            return Ok(false);
        }
        self.remember(previous);
        self.redo.clear();
        Ok(true)
    }
    fn remember(&mut self, character: Character) {
        if self.undo.len() == HISTORY_LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(character);
    }
    pub fn undo(&mut self) -> bool {
        let Some(previous) = self.undo.pop_back() else {
            return false;
        };
        self.redo
            .push(std::mem::replace(&mut self.character, previous));
        true
    }
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo.pop() else {
            return false;
        };
        let previous = std::mem::replace(&mut self.character, next);
        self.remember(previous);
        true
    }
}
