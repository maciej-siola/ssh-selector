# SSH Selector CLI

A command-line interface tool designed to simplify the management and selection of SSH configurations. This tool allows users to quickly list, select, add, and remove SSH connection details, streamlining the process of connecting to remote servers.

## Features

*   **List Configurations**: View all your saved SSH connection aliases.
*   **Connect to Host**: Easily establish an SSH connection using a saved alias.
*   **Add Configuration**: Add new SSH connection details with an alias.
*   **Remove Configuration**: Delete existing SSH connection entries.
*   **Edit Configuration**: (Future Feature) Modify existing SSH connection details.

## Installation

### Prerequisites

*   Rust toolchain (Cargo): If you don't have Rust installed, you can get it from [rustup.rs](https://rustup.rs/).

### Building from Source

1.  Clone the repository:
    ```bash
    git clone <repository_url>
    cd ssh-selector
    ```
2.  Build the release version:
    ```bash
    cargo build --release
    ```
    The executable will be located in `target/release/ssh-selector`.

### Installing the Binary

After building, you can install the `ssh-selector` binary to your system's PATH:
```bash
cargo install --path .
```
This command will compile the project and place the executable in your Cargo bin directory (usually `~/.cargo/bin/`). Ensure this directory is in your system's PATH.

## Usage

The `ssh-selector` provides a simple and intuitive TUI.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
