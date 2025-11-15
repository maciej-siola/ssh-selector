use std::process::Command;

pub fn copy_to_clipboard(text: &str) -> bool {
    // Try different clipboard tools available on Linux
    let clipboard_commands = [
        ("wl-copy", Vec::new()),                    // Wayland
        ("xclip", vec!["-selection", "clipboard"]), // X11
        ("xsel", vec!["--clipboard", "--input"]),   // X11 alternative
    ];

    for (cmd, args) in &clipboard_commands {
        if let Ok(mut process) = Command::new(cmd)
            .args(args)
            .stdin(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null()) // Silence errors
            .spawn()
        {
            if let Some(stdin) = process.stdin.take() {
                use std::io::Write;
                let mut stdin = stdin;
                if stdin.write_all(text.as_bytes()).is_ok() {
                    drop(stdin); // Important: close stdin so clipboard tools know we're done
                    if process.wait().is_ok() {
                        return true; // Successfully copied
                    }
                }
            }
        }
    }
    false // No clipboard tool available or copying failed
}
