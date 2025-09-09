//! A simple Calls manager: keeps a list of possible guesses (all 10P4 permutations)
//! and filters the list after each feedback. It returns the first possible guess.

use std::collections::HashSet;

use crate::permutation::permute_digit;
use crate::{Digit, Guess, GuessResult};

const SET: [Digit; 10] = unsafe { std::mem::transmute([0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9]) };

// #[derive(Debug)]
pub struct Calls {
    history: Vec<(Guess, GuessResult)>,
    possibles: <HashSet<Guess> as IntoIterator>::IntoIter,
}

impl Default for Calls {
    fn default() -> Self {
        Self::new()
    }
}

impl Calls {
    pub fn new() -> Self {
        fn _map(d: [Digit; 4]) -> Guess {
            Guess(d)
        }
        Self {
            history: Vec::with_capacity(10),
            possibles: permute_digit::<10, 4>(&SET)
                .map(|guess| Guess(guess))
                .collect::<HashSet<_>>()
                .into_iter(),
        }
    }

    /// Return the next guess (choose the first remaining possible).
    pub fn guess(&mut self) -> Option<Guess> {
        loop {
            match self.possibles.next() {
                Some(guess) => {
                    if self
                        .history
                        .iter()
                        .all(|(former, result)| guess.matches(*former, *result))
                    {
                        return Some(guess);
                    }
                }
                None => return None,
            }
        }
    }

    /// Record feedback for a specific guess and filter the list of possibles.
    pub fn said(&mut self, guess: Guess, result: GuessResult) {
        self.history.push((guess, result));
        // Inconsistencies are removed on the next call to guess
    }

    // FIXME: Maybe return Iterator
    pub fn history(&self) -> &[(Guess, GuessResult)] {
        &self.history
    }
}
