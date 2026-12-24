//! The quick start, run by CI (`cargo run --example quick_start`).

use tinto::*;

fn main() {
    // Colour is decided from the environment; force it so the output below is fixed.
    control::set_override(true);

    let warning = "warning".yellow().bold();
    assert_eq!(warning.to_string(), "\x1b[1;33mwarning\x1b[0m");
    println!(
        "{warning}: {} is {}",
        "disk".cyan(),
        "92% full".red().on_black()
    );

    // Padding goes inside the escapes, so a background covers it.
    println!("[{:^10}]", "ok".black().on_green());

    // Hex strings and names parse; anything else becomes white.
    let brand: Color = "#1d4ed8".parse().unwrap_or(Color::Blue);
    println!("{}", "tinto".color(brand).italic());

    control::set_override(false);
    assert_eq!(warning.to_string(), "warning");
}
