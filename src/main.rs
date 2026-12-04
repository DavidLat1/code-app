use eframe::egui;

mod app;
mod session;
mod cli;
mod storage;
mod ui;

use app::CodeApp;
use cli::Cli;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    if cli.version {
        println!("code-app {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if let Some(cmd) = cli.command {
        return cli::handle_command(cmd);
    }

    // Start GUI
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("Code App - Coding Session Manager"),
        ..Default::default()
    };

    eframe::run_native(
        "Code App",
        options,
        Box::new(|cc| Ok(Box::new(CodeApp::new(cc)))),
    )
    .map_err(|error| anyhow::anyhow!(error.to_string()))?;

    Ok(())
}

// change 001 - Initial Rust project setup with eframe/egui UI framework
// change 002 - Convert native window errors into application errors
