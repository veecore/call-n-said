// use std::{fs::File, pin::Pin, time::Duration};

use eframe::egui::{self, Color32, RichText, Ui};
use mode::{AssistMode, BotVsBotMode, HumanVsBotMode, Mode};

mod helpers;
mod mode;
mod players;

#[allow(clippy::large_enum_variant)] // Game has plot-armour
#[derive(Default)]
pub enum AppScreen {
    #[default]
    MainMenu,
    // ResumingGame(ResumingGame),
    Game(Mode),
}

// // In development
// #[allow(dead_code)]
// pub struct ResumingGame {
//     file: Pin<Box<dyn Future<Output = File>>>,
//     dot: usize,
// }

// impl ResumingGame {
//     fn start() -> ResumingGame {
//         // Placeholder
//         ResumingGame {
//             file: Box::pin(async { File::open("last_game").unwrap() }),
//             dot: 0,
//         }
//     }

//     fn advance(&mut self, ui: &mut Ui) {
//         // Poll file
//         ui.centered_and_justified(|ui| {
//             ui.label(RichText::new("Resuming").strong().size(40.0).monospace());
//             std::thread::sleep(Duration::from_nanos(300));

//             ui.horizontal(|ui| {
//                 if self.dot < 6 {
//                     ui.label(
//                         RichText::new(".")
//                             .strong() /*.size(40.0)*/
//                             .monospace(),
//                     );
//                 } else {
//                     ui.add_space(40.0);
//                 }

//                 if self.dot == 12 {
//                     ui.label(RichText::new(".").strong().size(40.0).monospace());
//                 } else {
//                     ui.add_space(40.0);
//                 }

//                 if self.dot == 18 {
//                     ui.label(RichText::new(".").strong().size(40.0).monospace());
//                 } else {
//                     ui.add_space(40.0);
//                 }
//             })

//             // self.
//         });
//     }
// }

#[derive(Default)]
pub struct CallNSaidGame {
    current_screen: AppScreen,
}

impl CallNSaidGame {
    fn enter_game_room(&mut self, mode: impl Into<Mode>) {
        self.current_screen = AppScreen::Game(mode.into());
    }

    fn enter_main_menu(&mut self) {
        self.current_screen = AppScreen::MainMenu;
    }

    // fn enter_resuming(&mut self) {
    //     self.current_screen = AppScreen::ResumingGame(ResumingGame::start());
    // }

    fn main_menu_ui(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // Back button
            if ui
                .button(RichText::new("🎮 Resume").strong().monospace())
                .on_hover_ui(|ui| {
                    ui.label("Resume previously saved or interrupeted game");
                })
                .clicked()
            {
                // self.enter_resuming();
            }
        });

        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.2);

            ui.label(RichText::new("Call 'n' Said").font(egui::FontId::proportional(40.0)));
            ui.add_space(40.0);

            if ui
                .add_sized(
                    [200.0, 50.0],
                    egui::Button::new(RichText::new("🤖 Bot vs Bot").size(18.0))
                        .fill(Color32::from_rgb(80, 80, 120)),
                )
                .clicked()
            {
                self.enter_game_room(BotVsBotMode::default());
            }

            ui.add_space(15.0);

            if ui
                .add_sized(
                    [200.0, 50.0],
                    egui::Button::new(RichText::new("👤 Human vs Bot").size(18.0))
                        .fill(Color32::from_rgb(80, 120, 80)),
                )
                .clicked()
            {
                self.enter_game_room(HumanVsBotMode::default());
            }

            ui.add_space(15.0);

            if ui
                .add_sized(
                    [200.0, 50.0],
                    egui::Button::new(RichText::new("💡 Assist Mode").size(18.0))
                        .fill(Color32::from_rgb(120, 80, 80)),
                )
                .clicked()
            {
                self.enter_game_room(AssistMode::default());
            }
        });
    }

    fn game_room_ui(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // Back button
            if ui
                .button(RichText::new("◀ Back to Menu").strong())
                .clicked()
            {
                self.enter_main_menu();
            }
            // New game button
            if ui.button(RichText::new("🔄 New Game").strong()).clicked() {
                // Incase it has special restart logic or if it has fancy stuff
                self.game().expect("we're in game mode").restart(ui);
            }
        });
        // Back to menu might've been clicked
        if let Some(game) = self.game() {
            game.advance(ui);
        }
    }

    // Patch because the API isn't flowing
    fn game(&mut self) -> Option<&mut Mode> {
        match &mut self.current_screen {
            AppScreen::Game(mode) => Some(mode),
            _ => None,
        }
    }
}

impl eframe::App for CallNSaidGame {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Set a pleasant background color
        ctx.set_visuals(egui::Visuals {
            window_fill: Color32::from_rgb(25, 25, 35),
            panel_fill: Color32::from_rgb(35, 35, 45),
            widgets: egui::style::Widgets {
                noninteractive: egui::style::WidgetVisuals {
                    bg_fill: Color32::from_rgb(45, 45, 55),
                    weak_bg_fill: Color32::from_rgb(40, 40, 50),
                    bg_stroke: egui::Stroke::new(1.0, Color32::from_rgb(70, 70, 80)),
                    fg_stroke: egui::Stroke::new(1.0, Color32::from_rgb(180, 180, 200)),
                    corner_radius: egui::CornerRadius::same(4),
                    expansion: 0.0,
                },
                ..Default::default()
            },
            ..Default::default()
        });

        // Render the appropriate screen
        egui::CentralPanel::default().show(ctx, |ui| match &mut self.current_screen {
            AppScreen::MainMenu => self.main_menu_ui(ui),
            AppScreen::Game(_) => self.game_room_ui(ui),
            // AppScreen::ResumingGame(resuming_game) => resuming_game.advance(ui),
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), eframe::Error> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Call 'n' Said",
        native_options,
        Box::new(|_cc| Ok(Box::new(CallNSaidGame::default()))),
    )
}

// #[cfg(target_arch = "wasm32")]
// fn main() {
//     use eframe::wasm_bindgen::JsCast as _;
//     use eframe::web_sys;

//     // Redirect `log` message to `console.log` and friends:
//     eframe::WebLogger::init(log::LevelFilter::Debug).ok();

//     let web_options = eframe::WebOptions::default();

//     wasm_bindgen_futures::spawn_local(async {
//         let document = web_sys::window()
//             .expect("No window")
//             .document()
//             .expect("No document");

//         let canvas = document
//             .get_element_by_id("the_canvas_id")
//             .expect("Failed to find the_canvas_id")
//             .dyn_into::<web_sys::HtmlCanvasElement>()
//             .expect("the_canvas_id was not a HtmlCanvasElement");

//         let start_result = eframe::WebRunner::new()
//             .start(
//                 canvas,
//                 web_options,
//                 Box::new(|_cc| Ok(Box::new(CallNSaidGame::default()))),
//             )
//             .await;

//         // Remove the loading text and spinner:
//         if let Some(loading_text) = document.get_element_by_id("loading_text") {
//             match start_result {
//                 Ok(_) => {
//                     loading_text.remove();
//                 }
//                 Err(e) => {
//                     loading_text.set_inner_html(
//                         "<p> The app has crashed. See the developer console for details. </p>",
//                     );
//                     panic!("Failed to start eframe: {e:?}");
//                 }
//             }
//         }
//     });
// }
