mod ui;
mod operacje;

mod no_sync;

use ui::app::Program;
// use ui::jezyki::Language; 

// use iced::*;

// use iced::widget::{button, column, row, text};

// #[tokio::main]
fn main() -> iced::Result {
    
    iced::application(Program::new, Program::update, Program::view)
        .title("Rachunki")
        .subscription(Program::subscription) 
        .run()
}

