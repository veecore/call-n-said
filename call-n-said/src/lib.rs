//! Core game types: Digit, Guess, GuessResult

mod permutation;
pub mod solvers;

use std::convert::TryFrom;
use std::error::Error;
use std::fmt::Display;

use rand::rng;
use rand::seq::SliceRandom as _;

/// Digit enum for 0..=9. Using explicit variants (no unsafe).
#[derive(Eq, PartialEq, Hash, Clone, Copy, Debug)]
#[repr(u8)]
pub enum Digit {
    D0 = 0,
    D1 = 1,
    D2 = 2,
    D3 = 3,
    D4 = 4,
    D5 = 5,
    D6 = 6,
    D7 = 7,
    D8 = 8,
    D9 = 9,
}

impl Digit {
    pub const SET: [Self; 10] = [
        Digit::D0,
        Digit::D1,
        Digit::D2,
        Digit::D3,
        Digit::D4,
        Digit::D5,
        Digit::D6,
        Digit::D7,
        Digit::D8,
        Digit::D9,
    ];
}

impl TryFrom<u8> for Digit {
    type Error = &'static str;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Digit::D0),
            1 => Ok(Digit::D1),
            2 => Ok(Digit::D2),
            3 => Ok(Digit::D3),
            4 => Ok(Digit::D4),
            5 => Ok(Digit::D5),
            6 => Ok(Digit::D6),
            7 => Ok(Digit::D7),
            8 => Ok(Digit::D8),
            9 => Ok(Digit::D9),
            _ => Err("digit out of range"),
        }
    }
}

impl From<Digit> for u8 {
    fn from(d: Digit) -> Self {
        d as u8
    }
}

impl Display for Digit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ch = match self {
            Digit::D0 => "0",
            Digit::D1 => "1",
            Digit::D2 => "2",
            Digit::D3 => "3",
            Digit::D4 => "4",
            Digit::D5 => "5",
            Digit::D6 => "6",
            Digit::D7 => "7",
            Digit::D8 => "8",
            Digit::D9 => "9",
        };
        f.write_str(ch)
    }
}

/// A 4-digit guess made of unique digits
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Guess(pub [Digit; 4]);

impl Display for Guess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for d in &self.0 {
            write!(f, "{}", d)?;
        }
        Ok(())
    }
}

/// Feedback for a guess: `deads` = correct digit in correct position,
/// `injures` = correct digit but wrong position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GuessResult {
    pub deads: u8,
    pub injures: u8,
}

impl GuessResult {
    pub const ZERO: Self = Self::zero();

    // In no specific order
    pub const ALL: [Self; 14] = {
        const fn grade(deads: u8, injures: u8) -> GuessResult {
            match GuessResult::new(deads, injures) {
                Ok(guess) => guess,
                Err(_) => unreachable!(),
            }
        }

        [
            grade(0, 0),
            grade(0, 1),
            grade(0, 2),
            grade(0, 3),
            grade(0, 4),
            grade(1, 0),
            grade(1, 1),
            grade(1, 2),
            grade(1, 3),
            grade(2, 0),
            grade(2, 1),
            grade(2, 2),
            grade(3, 0),
            // grade(3, 1), Can't have
            grade(4, 0),
        ]
    };

    pub const WIN: Self = GuessResult {
        deads: 4,
        injures: 0,
    };

    pub const fn new(deads: u8, injures: u8) -> Result<Self, GuessResultError> {
        if deads > 4 {
            return Err(GuessResultError {
                msg: "deads must be 0..=4",
            });
        }

        if injures > 4 {
            return Err(GuessResultError {
                msg: "injures must be 0..=4",
            });
        }

        if deads + injures > 4 {
            return Err(GuessResultError {
                msg: "deads + injures cannot exceed 4",
            });
        }

        if deads == 3 && injures == 1 {
            return Err(GuessResultError {
                msg: "A score of 3 deads and 1 injure is impossible",
            });
        }

        Ok(Self { deads, injures })
    }

    pub const fn zero() -> Self {
        Self {
            deads: 0,
            injures: 0,
        }
    }

    pub const fn is_win(self) -> bool {
        self.deads == 4
    }

    pub const fn const_eq(self, other: Self) -> bool {
        (self.deads == other.deads) && (self.injures == other.injures)
    }

    /// update from a digit comparison: `i` is position in self being checked,
    /// `i2` is position in other guess where same digit was found.
    fn update_from_positions(&mut self, i: usize, i2: usize) {
        if i == i2 {
            self.deads += 1;
        } else {
            self.injures += 1;
        }
    }
}

impl Display for GuessResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}d {}j", self.deads, self.injures)
    }
}

#[derive(Debug)]
pub struct GuessResultError {
    msg: &'static str,
}

impl Display for GuessResultError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.msg)
    }
}

impl Error for GuessResultError {}

impl Guess {
    /// Compute the result you would get if `other` is compared to `self`.
    /// (i.e. `self` is the secret, `other` is the guess)
    pub fn score(self, other: Guess) -> GuessResult {
        // TODO: make const for no reason

        let mut res = GuessResult::zero();

        for (i_other, &digit) in other.0.iter().enumerate() {
            if let Some(i_self) = self.0.iter().position(|&d| d == digit) {
                res.update_from_positions(i_self, i_other);
            }
        }

        res
    }

    /// Check if this guess is consistent with a previous guess and its result.
    pub fn matches(self, other: Guess, result: GuessResult) -> bool {
        self.score(other) == result
    }

    /// Generate a random guess with unique digits.
    pub fn random() -> Guess {
        let mut rng = rng();
        let mut pick = Digit::SET;
        pick.shuffle(&mut rng);
        Guess([pick[0], pick[1], pick[2], pick[3]])
    }

    pub fn non_overlapping_randoms() -> (Guess, Guess) {
        let mut rng = rng();
        let mut pick = Digit::SET;
        pick.shuffle(&mut rng);
        let guess_one = Guess([pick[0], pick[1], pick[2], pick[3]]);
        let guess_two = Guess([pick[4], pick[5], pick[6], pick[7]]);
        (guess_one, guess_two)
    }

    pub const fn non_overlapping_randoms_const() -> (Guess, Guess) {
        let pick = Digit::SET;
        let guess_one = Guess([pick[0], pick[1], pick[2], pick[3]]);
        let guess_two = Guess([pick[4], pick[5], pick[6], pick[7]]);
        (guess_one, guess_two)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guess_scoring() {
        // secret 1234 vs guess 1243 => positions:
        // 1 at pos0 -> dead
        // 2 at pos1 -> dead
        // 4 at pos3 vs pos2 in secret -> injure
        // 3 at pos2 vs pos3 in secret -> injure
        let secret = Guess([Digit::D1, Digit::D2, Digit::D3, Digit::D4]);
        let guess = Guess([Digit::D1, Digit::D2, Digit::D4, Digit::D3]);
        let r = secret.score(guess);
        assert_eq!(r.deads, 2);
        assert_eq!(r.injures, 2);
    }
}
