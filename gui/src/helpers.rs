use call_n_said::{Digit, Guess, GuessResult};
use eframe::egui::{self, Color32, RichText, ScrollArea, Ui};
use egui_extras::StripBuilder;

use crate::players::Player;

pub fn parse_guess(s: &str) -> Result<Guess, &'static str> {
    if s.len() != 4 {
        return Err("Must be 4 digits");
    }
    let mut digits = [Digit::D0; 4];
    // FIXME: Remove
    let mut seen = std::collections::HashSet::new();
    for (i, c) in s.chars().enumerate() {
        let d = c.to_digit(10).ok_or("Invalid character")?;
        if !seen.insert(d) {
            return Err("Digits must be unique");
        }
        digits[i] = Digit::try_from(d as u8).unwrap();
    }
    Ok(Guess(digits))
}

pub fn parse_guess_result(deads: &str, injures: &str) -> Result<GuessResult, String> {
    let deads = deads.parse::<u8>().map_err(|err| format!("🎯: {err}"))?;

    let injures = injures.parse::<u8>().map_err(|err| format!("🎪: {err}"))?;

    GuessResult::new(deads, injures).map_err(|err| err.to_string())
}

#[derive(Default)]
pub struct GuessResultInput {
    // guess: Option<Guess>,
    last_error: Option<String>,
    deads: String,
    injures: String,
}

impl GuessResultInput {
    // pub fn guess(&mut self, guess: Guess) {
    //     self.guess = guess
    // }

    pub fn get_from_ui(&mut self, ui: &mut Ui, guess: Guess) -> Option<GuessResult> {
        ui.add_space(15.0);
        ui.separator();
        ui.add_space(10.0);

        let result = ui
            .vertical_centered(|ui| {
                // FIXME
                // Display the guess digits with monospace font
                ui.horizontal(|ui| {
                    for digit in guess.0 {
                        ui.label(RichText::new(digit.to_string()).monospace().size(16.0));
                    }
                });
                ui.add_space(10.0);

                // Display deads and injures with icons
                ui.horizontal(|ui| {
                    ui.colored_label(
                        Color32::from_rgb(220, 80, 80),
                        RichText::new("🎯").size(14.0),
                    );
                    let response =
                        ui.add(egui::TextEdit::singleline(&mut self.deads).char_limit(1));
                    ui.add_space(2.0);

                    if self.deads.is_empty() {
                        response.request_focus();
                    }

                    // Move to injures
                    let dead_is_done =
                        response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                    ui.colored_label(
                        Color32::from_rgb(220, 180, 80),
                        RichText::new("🎪").size(14.0),
                    );
                    let response =
                        ui.add(egui::TextEdit::singleline(&mut self.injures).char_limit(1));

                    let lost_focus = response.lost_focus();
                    if dead_is_done && (lost_focus || self.injures.is_empty()) {
                        response.request_focus();
                    }

                    if lost_focus && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        match parse_guess_result(&self.deads, &self.injures) {
                            Ok(guess_result) => {
                                self.deads.clear();
                                self.injures.clear();
                                self.last_error = None;
                                return Some(guess_result);
                            }
                            Err(err) => {
                                self.last_error = Some(err);
                            }
                        }
                    }
                    None
                })
                .inner
            })
            .inner;

        ui.add_space(5.0);
        ui.vertical_centered(|ui| {
            if let Some(err) = &self.last_error {
                ui.colored_label(Color32::RED, err);
            } else {
                ui.label(RichText::new("Press Enter to submit").weak().small());
            }
        });

        result
    }
}

#[derive(Default)]
pub struct GuessInput {
    last_error: Option<&'static str>,
    buf: String,
}

impl GuessInput {
    pub fn get_from_ui(&mut self, ui: &mut Ui) -> Option<Guess> {
        // Input area for human player on their turn
        ui.add_space(15.0);
        ui.separator();
        ui.add_space(10.0);

        // Simple input field
        ui.vertical_centered(|ui| {
            ui.label("Enter your guess:");
            ui.add_space(5.0);

            let response = ui.add(
                egui::TextEdit::singleline(&mut self.buf)
                    .desired_width(100.0)
                    .font(egui::TextStyle::Monospace)
                    .char_limit(4),
            );

            let lost_focus = response.lost_focus();
            if lost_focus || self.buf.is_empty() {
                response.request_focus();
            }

            // Auto-submit on Enter
            if lost_focus && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                match parse_guess(&self.buf) {
                    Ok(guess) => {
                        self.buf.clear();
                        self.last_error = None;
                        return Some(guess);
                    }
                    Err(err) => {
                        self.last_error = Some(err);
                    }
                }
            }

            ui.add_space(5.0);
            if let Some(err) = self.last_error {
                ui.colored_label(Color32::RED, err);
            } else {
                ui.label(RichText::new("Press Enter to submit").weak().small());
            }
            return None;
        })
        .inner
    }
}

#[derive(Default)]
pub struct HumanPassword {
    last_error: Option<&'static str>,
    inner: HumanPasswordState,
}

pub enum HumanPasswordState {
    Entering(String),
    Entered(Guess),
}

impl Default for HumanPasswordState {
    fn default() -> Self {
        Self::Entering(String::new())
    }
}

impl HumanPassword {
    pub fn get_from_ui(&mut self, ui: &mut Ui) -> Option<Guess> {
        match &mut self.inner {
            HumanPasswordState::Entering(_) => {
                ui.vertical_centered_justified(|ui| {
                    ui.heading("Enter your 4-digit password");
                    ui.label("(must be unique digits)");

                    let buf = self.buf().unwrap();

                    let response = ui.add(egui::TextEdit::singleline(buf).char_limit(4));

                    if buf.is_empty() {
                        response.request_focus();
                    }

                    let enter_pressed =
                        response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let button_clicked = ui.button("Set Password").clicked();

                    if enter_pressed || button_clicked {
                        self.parse();
                    }

                    if let Some(err) = self.last_error() {
                        response.request_focus();
                        ui.colored_label(Color32::RED, err);
                    }
                });

                // // early return?; caused a kinda glitch
                // if let HumanPasswordState::Entered(guess) = password.inner {
                //     Some(guess)
                // } else {
                //     None
                // }
                None
            }
            HumanPasswordState::Entered(guess) => Some(*guess),
        }
    }

    pub fn parse(&mut self) {
        if let HumanPasswordState::Entering(buf) = &self.inner {
            match parse_guess(&buf) {
                Ok(guess) => {
                    self.inner = HumanPasswordState::Entered(guess);
                    self.last_error = None;
                }
                Err(err) => self.last_error = Some(err),
            }
        }
    }

    fn buf(&mut self) -> Option<&mut String> {
        if let HumanPasswordState::Entering(buf) = &mut self.inner {
            Some(buf)
        } else {
            None
        }
    }

    fn last_error(&self) -> Option<&'static str> {
        self.last_error
    }
}

// Get if the player with this history has won
pub fn is_winner(history: &[(Guess, GuessResult)]) -> bool {
    if let Some(last) = history.last() {
        last.1.is_win()
    } else {
        false
    }
}

pub fn announce_winner<'a>(ui: &mut Ui, player: impl Into<Player<'a>>, password: Guess) {
    let player = player.into();
    ui.add_space(ui.available_height() * 0.2);

    ui.vertical_centered(|ui| {
        ui.colored_label(
            // player.color,
            Color32::from_rgb(220, 80, 80),
            RichText::new(format!("🎉🎉 Winner: {} 🎉🎉", player.name))
                .size(18.0)
                .strong(),
        );
        ui.add_space(5.0);
        ui.colored_label(
            player.color,
            RichText::new(format!("Password: {}", password))
                .size(18.0)
                .strong(),
        );
    });
}

pub fn column(ui: &mut Ui, mut f: impl FnMut(&mut Ui)) {
    let frame = egui::Frame::group(ui.style()).inner_margin(egui::Margin::symmetric(15, 10));

    frame.show(ui, |ui| f(ui));
}

// We should ensure the columns passed is known at comp-time
pub fn typical_board<const N: usize>(ui: &mut Ui, f: impl FnMut(&mut [Ui])) {
    ScrollArea::vertical().show(ui, |ui| {
        // Set up the main layout with equal columns
        StripBuilder::new(ui)
            .size(egui_extras::Size::initial(30.0)) // Game area
            .vertical(|mut strip| {
                strip.cell(|ui| ui.columns(N, f));
            })
    });
}

pub struct DisplayHistory<'a> {
    player: Player<'a>,
    history: &'a [(Guess, GuessResult)],
}

impl<'a> DisplayHistory<'a> {
    pub fn new(
        player: impl Into<Player<'a>>,
        history: &'a [(Guess, GuessResult)],
    ) -> DisplayHistory<'a> {
        DisplayHistory {
            history,
            player: player.into(),
        }
    }
}

impl<'a> DisplayHistory<'a> {
    pub fn display(self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.colored_label(
                self.player.color,
                RichText::new(self.player.name.to_string())
                    .size(18.0)
                    .strong(),
            );

            ui.add_space(ui.available_width() - 60.0);
            ui.label(RichText::new(format!("Score: {}", self.player.score)).strong());
        });

        ui.add_space(5.0);
        ui.separator();
        ui.add_space(10.0);

        // Guess history
        if self.history.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new("No guesses yet")
                        .italics()
                        .color(Color32::from_gray(120)),
                );
            });
        } else {
            // FIXME: Make iter return owned of these. Guess is just 4 bytes,
            // GuessResult is just 2, creating an 8 byte ref?
            for (i, (guess, result)) in self.history.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{}.", i + 1)).weak());

                    // Display the guess digits with monospace font
                    for digit in guess.0 {
                        ui.label(RichText::new(digit.to_string()).monospace().size(16.0));
                    }

                    ui.add_space(10.0);

                    // Display deads and injures with icons
                    ui.horizontal(|ui| {
                        ui.colored_label(
                            Color32::from_rgb(220, 80, 80),
                            RichText::new(format!("🎯{} ", result.deads)).size(14.0),
                        );
                        ui.colored_label(
                            Color32::from_rgb(220, 180, 80),
                            RichText::new(format!("🎪{}", result.injures)).size(14.0),
                        );
                    });
                });
                ui.add_space(5.0);
            }
        }
    }
}
