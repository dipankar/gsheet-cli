# Installation

## Quick Install

The easiest way to install gsheet-cli is using the install script:

```bash
curl -fsSL https://raw.githubusercontent.com/dipankar/gsheet-cli/main/install.sh | bash
```

### Install Script Options

| Option | Description |
|--------|-------------|
| `--prefix DIR` | Installation prefix (default: `~/.local`) |
| `--completions` | Install shell completions |
| `--no-modify-path` | Don't modify shell profile |
| `--help` | Show help message |

Example with options:

```bash
./install.sh --prefix ~/.local --completions
```

The script will:

1. Check for Rust (install via rustup if missing)
2. Build gsheet-cli from source
3. Install the binary to `PREFIX/bin`
4. Optionally install shell completions
5. Optionally add `PREFIX/bin` to your PATH

## From crates.io

```bash
cargo install gsheet-cli
```

This installs the `gsheet` binary to `~/.cargo/bin`.

## From Source

gsheet-cli is built with Rust. Clone and build from source:

```bash
# Clone the repository
git clone https://github.com/dipankar/gsheet-cli.git
cd gsheet-cli

# Build in release mode
cargo build --release

# The binary is at target/release/gsheet
```

## Add to PATH

Copy the binary to a location in your PATH:

=== "Linux/macOS"

    ```bash
    cp target/release/gsheet ~/.local/bin/
    # or
    sudo cp target/release/gsheet /usr/local/bin/
    ```

=== "Windows"

    ```powershell
    copy target\release\gsheet.exe C:\Users\%USERNAME%\bin\
    # Add C:\Users\%USERNAME%\bin to your PATH
    ```

## Verify Installation

```bash
gsheet --version
# gsheet-cli 0.1.0
```

## Shell Completions

Generate shell completions for better CLI experience:

=== "Bash"

    ```bash
    gsheet completions bash > ~/.local/share/bash-completion/completions/gsheet
    source ~/.local/share/bash-completion/completions/gsheet
    ```

=== "Zsh"

    ```bash
    gsheet completions zsh > ~/.zfunc/_gsheet
    # Add to ~/.zshrc: fpath=(~/.zfunc $fpath)
    ```

=== "Fish"

    ```bash
    gsheet completions fish > ~/.config/fish/completions/gsheet.fish
    ```

=== "PowerShell"

    ```powershell
    gsheet completions powershell >> $PROFILE
    ```

## Dependencies

gsheet-cli uses the following key dependencies:

| Dependency | Purpose |
|------------|---------|
| `google-sheets4` | Google Sheets API v4 client |
| `google-script1` | Google Apps Script API client |
| `duckdb` | Local caching database |
| `clap` | Command-line argument parsing |
| `tokio` | Async runtime |

## Troubleshooting

### Build Errors

If you encounter build errors:

1. Ensure Rust is up to date: `rustup update`
2. Install required system libraries:

=== "Ubuntu/Debian"

    ```bash
    sudo apt-get install pkg-config libssl-dev
    ```

=== "macOS"

    ```bash
    brew install openssl pkg-config
    ```

=== "Fedora"

    ```bash
    sudo dnf install openssl-devel pkg-config
    ```

### Permission Denied

If you get "permission denied" when running gsheet:

```bash
chmod +x ~/.local/bin/gsheet
```

## Next Steps

- [Set up authentication](authentication.md)
- [Follow the quick start guide](quickstart.md)
