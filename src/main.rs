mod app;
mod messages;
mod state;
mod ui;
mod terminal;

fn main() -> iced::Result {
    iced::application(app::boot, app::update, app::view)
        // Register the Exo 2 font file with Iced
        .font(include_bytes!("../assets/fonts/Exo2-VariableFont_wght.ttf").as_slice())
        // Set Exo 2 as the application's default font
        .default_font(ui::theme::UI_FONT)
        .window_size((1000, 600))
        .subscription(app::subscription)
        .run()
}
