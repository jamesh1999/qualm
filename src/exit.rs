use std::ops::{BitOr, BitOrAssign};

/// The exit code of the `check` command, as a combination of flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExitCode(u8);

impl ExitCode {
    /// The code with no flags set.
    pub const fn empty() -> Self {
        Self(0)
    }

    /// At least one violation of a rule was found.
    pub const VIOLATIONS: Self = Self(0x1);
    /// At least one LLM call failed.
    pub const LLM_ERRORS: Self = Self(0x2);

    /// The underlying bits of the code.
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Whether no flags are set.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Whether every flag of `other` is set in this code.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl BitOr for ExitCode {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for ExitCode {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl From<ExitCode> for i32 {
    fn from(code: ExitCode) -> Self {
        code.bits() as i32
    }
}
