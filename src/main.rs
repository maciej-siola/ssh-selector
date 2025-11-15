mod app;
mod ssh;
mod ui;
mod utils;

use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{env, error::Error, io};

use app::App;
use ui::run_ui;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    // Parse command line arguments
    if args.len() > 1 {
        match args[1].as_str() {
            "--help" | "-h" => {
                print_usage();
                return Ok(());
            }
            _ => {
                eprintln!("Unknown argument: {}", args[1]);
                print_usage();
                return Ok(());
            }
        }
    }

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run it
    let app = App::new();
    let res = run_ui(&mut terminal, app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

fn print_usage() {
    println!("SSH Host Selector");
    println!();
    println!("USAGE:");
    println!("    ssh-selector                    # Interactive mode");
    println!();
    println!("CONTROLS:");
    println!("    ↑/↓ or j/k     - Navigate hosts");
    println!("    Enter/Space    - Connect to selected host");
    println!("    c              - Copy SSH command to clipboard and exit");
    println!("    d/Tab          - Toggle details panel");
    println!("    h/F1           - Show help");
    println!("    ESC/q          - Quit");
    println!();
    println!("CLIPBOARD REQUIREMENTS:");
    println!("    sudo dnf install wl-clipboard   # For Wayland (recommended)");
    println!("    sudo dnf install xclip          # For X11");
}
