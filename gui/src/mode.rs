// Advance re-renders the ui and advances game logic

use std::borrow::Cow;

use call_n_said::{Guess, calls::Calls};
use eframe::egui::{Color32, RichText, Ui};

use crate::{
    helpers::{
        DisplayHistory, GuessResultInput, announce_winner, column, is_winner, typical_board,
    },
    players::{Bot, Human, Player},
};

pub enum Mode {
    HumanVsBot(HumanVsBotMode),
    BotVsBot(BotVsBotMode),
    Assist(AssistMode),
}

impl From<HumanVsBotMode> for Mode {
    fn from(value: HumanVsBotMode) -> Self {
        Self::HumanVsBot(value)
    }
}

impl From<BotVsBotMode> for Mode {
    fn from(value: BotVsBotMode) -> Self {
        Self::BotVsBot(value)
    }
}

impl From<AssistMode> for Mode {
    fn from(value: AssistMode) -> Self {
        Self::Assist(value)
    }
}

impl Mode {
    pub fn advance(&mut self, ui: &mut Ui) {
        match self {
            Mode::HumanVsBot(human_vs_bot_mode) => human_vs_bot_mode.advance(ui),
            Mode::BotVsBot(bot_vs_bot_mode) => bot_vs_bot_mode.advance(ui),
            Mode::Assist(assist_mode) => assist_mode.advance(ui),
        }
    }

    pub fn restart(&mut self, _ui: &mut Ui) {
        match self {
            Mode::HumanVsBot(human_vs_bot_mode) => *human_vs_bot_mode = HumanVsBotMode::default(),
            Mode::BotVsBot(bot_vs_bot_mode) => *bot_vs_bot_mode = BotVsBotMode::default(),
            Mode::Assist(assist_mode) => *assist_mode = AssistMode::default(),
        }
    }
}

pub struct BotVsBotMode {
    bot_a: Bot,
    bot_b: Bot,
}

impl BotVsBotMode {
    fn advance(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.heading(RichText::new(format!(
                "{} 🎮 {}",
                self.bot_a.chosen_name, self.bot_b.chosen_name
            )));
            ui.add_space(10.0);
        });

        typical_board::<2>(ui, |columns| {
            column(&mut columns[0], |ui| {
                DisplayHistory::new(&self.bot_a, self.bot_a.history()).display(ui);
            });

            column(&mut columns[1], |ui| {
                DisplayHistory::new(&self.bot_b, &self.bot_b.history()).display(ui);
            });
        });

        if is_winner(&self.bot_a.history()) {
            announce_winner(ui, &self.bot_a, self.bot_a.password);
        } else if is_winner(&self.bot_b.history()) {
            announce_winner(ui, &self.bot_b, self.bot_b.password);
        } else {
            // FIXME: This shouldn't be moving
            ui.add_space(100.0);
            ui.vertical_centered(|ui| {
                if ui.button("Next Turn").clicked() {
                    self.next_turn();
                };
            });
        }
    }

    fn next_turn(&mut self) {
        // B is always first... we should see it win more
        // A has called less than b, so it's next
        if self.bot_a.history().len() < self.bot_b.history().len() {
            let guess = self.bot_a.guess().unwrap();
            let result = self.bot_b.score(guess);
            self.bot_a.said(guess, result);
        } else {
            let guess = self.bot_b.guess().unwrap();
            let result = self.bot_a.score(guess);
            self.bot_b.said(guess, result);
        }
    }
}

impl Default for BotVsBotMode {
    fn default() -> Self {
        Self {
            bot_a: Bot::default().set_name("Bot A"),
            bot_b: Bot::default().set_name("Bot B"),
        }
    }
}

pub struct AssistMode {
    assists: Calls,
    chosen_name: Cow<'static, str>,
    pending_result: GuessResultInput,
    last_guess: Option<Guess>,
}

impl AssistMode {
    fn advance(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.heading(RichText::new(format!("{} 🎮 Opponent", self.chosen_name)));
            ui.add_space(10.0);
        });

        typical_board::<1>(ui, |columns| {
            column(&mut columns[0], |ui| {
                DisplayHistory::new(&*self, self.assists.history()).display(ui);

                match self.last_guess {
                    None => {
                        let next_guess = self.assists.guess();
                        self.last_guess = next_guess;
                    }
                    Some(guess) => {
                        if let Some(result) = self.pending_result.get_from_ui(ui, guess) {
                            self.assists.said(guess, result);
                            self.last_guess = None;
                        }
                    }
                }
            });
        });
    }
}

impl Default for AssistMode {
    fn default() -> Self {
        Self {
            assists: Calls::default(),
            chosen_name: "You".into(),
            pending_result: GuessResultInput::default(),
            last_guess: None,
        }
    }
}

impl<'a> From<&'a AssistMode> for Player<'a> {
    fn from(value: &'a AssistMode) -> Self {
        // Steel blue
        Self {
            name: &value.chosen_name,
            color: Color32::from_rgb(70, 130, 180),
            score: 0,
        }
    }
}

#[derive(Default)]
pub struct HumanVsBotMode {
    human: Human,
    bot: Bot,
}

impl HumanVsBotMode {
    fn advance(&mut self, ui: &mut Ui) {
        if let Some(humman_password) = self.human.password.get_from_ui(ui) {
            ui.vertical_centered(|ui| {
                ui.heading(RichText::new(format!(
                    "{} 🎮 {}",
                    self.human.chosen_name, self.bot.chosen_name
                )));
                ui.add_space(10.0);
            });

            typical_board::<2>(ui, |columns| {
                column(&mut columns[0], |ui| {
                    DisplayHistory::new(&self.human, &self.human.history).display(ui);

                    if is_winner(&self.bot.history()) || is_winner(&self.human.history) {
                        return;
                    }

                    if !self.is_bot_turn() {
                        if let Some(guess) = self.human.current_guess.get_from_ui(ui) {
                            self.record_human_guess(guess);
                        }
                    }
                });

                column(&mut columns[1], |ui| {
                    DisplayHistory::new(&self.bot, self.bot.history()).display(ui);
                });
            });

            if is_winner(&self.human.history) {
                announce_winner(ui, &self.human, humman_password);
            } else if is_winner(&self.bot.history()) {
                announce_winner(ui, &self.bot, self.bot.password);
            } else if self.is_bot_turn() {
                self.make_bot_guess(humman_password);
            }
        }
    }

    fn is_bot_turn(&self) -> bool {
        self.human.history.len() > self.bot.history().len()
    }

    fn record_human_guess(&mut self, guess: Guess) {
        let result = self.bot.score(guess);
        self.human.history.push((guess, result));
    }

    fn make_bot_guess(&mut self, humman_password: Guess) -> Option<()> {
        // FIXME: Can't remember
        let guess = self.bot.guess()?;
        let bot_score = humman_password.score(guess);
        self.bot.said(guess, bot_score);
        Some(())
    }
}
