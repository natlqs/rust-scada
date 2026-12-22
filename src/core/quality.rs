use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Quality {
    Good = 0x00,
    Uncertain = 0x40,
    Bad = 0x80,
}

impl Quality {
    pub fn is_good(&self) -> bool {
        matches!(self, Quality::Good)
    }

    pub fn is_bad(&self) -> bool {
        matches!(self, Quality::Bad)
    }

    pub fn is_uncertain(&self) -> bool {
        matches!(self, Quality::Uncertain)
    }

    pub fn to_severity(&self) -> u8 {
        match self {
            Quality::Good => 0,
            Quality::Uncertain => 1,
            Quality::Bad => 2,
        }
    }

    pub fn from_opc_ua(status: u32) -> Self {
        if status & 0xC0000000 == 0 {
            Quality::Good
        } else if status & 0x40000000 != 0 {
            Quality::Uncertain
        } else {
            Quality::Bad
        }
    }
}

impl Default for Quality {
    fn default() -> Self {
        Quality::Bad
    }
}

impl fmt::Display for Quality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}
