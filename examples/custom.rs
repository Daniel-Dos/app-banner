use app_banner::{Banner, Color, ColorChoice, Theme};

fn main() {
    Banner::new("minha-cli")
        .version(env!("CARGO_PKG_VERSION"))
        .description("Exemplo de banner customizado")
        .authors("Daniel Dias")
        .theme(Theme::new(Color::Rgb(255, 140, 0), Color::BrightBlack))
        .color_choice(ColorChoice::Always)
        .print();
}
