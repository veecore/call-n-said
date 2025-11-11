use std::{borrow::Cow, fmt::Display};

use call_n_said::{Guess, GuessResult, solvers::Solver};
use eframe::egui::Color32;

use crate::helpers::{GuessInput, HumanPassword};

pub struct Bot {
    pub password: Guess,
    pub inner: Solver,
    pub chosen_name: Cow<'static, str>,
}

impl Bot {
    pub fn set_name(mut self, name: impl Into<Cow<'static, str>>) -> Bot {
        self.chosen_name = name.into();
        self
    }

    pub fn score(&self, other: Guess) -> GuessResult {
        self.password.score(other)
    }
}

impl Default for Bot {
    fn default() -> Self {
        Self {
            password: Guess::random(),
            inner: Solver::fusion(),
            chosen_name: "Bot".into(),
        }
    }
}

impl std::ops::Deref for Bot {
    type Target = Solver;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl std::ops::DerefMut for Bot {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

pub struct Human {
    pub password: HumanPassword,
    pub history: Vec<(Guess, GuessResult)>,
    pub chosen_name: Cow<'static, str>,

    pub current_guess: GuessInput,
}

impl Human {
    // This is implemented for completeness and future use
    #[allow(dead_code)]
    pub fn set_name(mut self, name: impl Into<Cow<'static, str>>) -> Human {
        self.chosen_name = name.into();
        self
    }
}

impl Default for Human {
    fn default() -> Self {
        Self {
            password: HumanPassword::default(),
            current_guess: GuessInput::default(),
            history: Vec::new(),
            chosen_name: "You".into(),
        }
    }
}

pub struct Player<'a> {
    pub name: &'a dyn Display,
    pub color: Color32,
    pub score: usize,
}

impl<'a> From<&'a Human> for Player<'a> {
    fn from(value: &'a Human) -> Self {
        // Green
        Self {
            name: &value.chosen_name,
            color: Color32::from_rgb(60, 180, 75),
            score: 0,
        }
    }
}

impl<'a> From<&'a Bot> for Player<'a> {
    fn from(value: &'a Bot) -> Self {
        // Steel blue
        Self {
            name: &value.chosen_name,
            color: Color32::from_rgb(70, 130, 180),
            score: 0,
        }
    }
}
