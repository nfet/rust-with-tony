# Set Up Rust

The written version of **Beginner #1: Install Rust**. By the end you'll
have Rust and the RustRover editor installed, and you'll have checked
that both work.

## 1. Install Rust

Rust is installed with **rustup**, the official installer. It installs
the latest stable Rust and keeps it up to date.

### macOS

1. Install Apple's command line tools (Rust needs their *linker*, the
   program that joins the compiled pieces into one program):
   ```sh
   xcode-select --install
   ```
2. Install Rust:
   ```sh
   curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
   ```
   Press Enter to accept the default install. When it finishes you'll
   see `Rust is installed now. Great!`

#### Alternative: Homebrew

If you already use [Homebrew](https://brew.sh), you can install rustup
with it instead of step 2:

```sh
brew install rustup
rustup default stable
```

Homebrew doesn't put `cargo` and `rustc` on your PATH, so add this line
to `~/.zshrc`, then open a new terminal:

```sh
export PATH="/opt/homebrew/opt/rustup/bin:$PATH"
```

### Linux

1. Install a C compiler, which includes a linker. On Ubuntu or Debian:
   ```sh
   sudo apt install build-essential
   ```
   On other distributions, install GCC or Clang with your package manager.
2. Install Rust with the same command as macOS:
   ```sh
   curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
   ```

### Windows

1. Go to <https://www.rust-lang.org/tools/install> and download
   `rustup-init.exe`.
2. Run it. If Visual Studio isn't installed, the installer offers to
   install what Rust needs. Accept it.
3. Accept the default install.

## 2. Check that it works

**Open a new terminal window** (the old one doesn't know Rust is there
yet), then run:

```sh
rustc --version
cargo --version
```

Each prints a version number, like `rustc 1.100.1 (...)`. If it does,
Rust is installed.

### `command not found`?

- **You used a terminal opened before the install.** Close it, open a
  new one, and try again. This is the most common one.
  On macOS or Linux you can also fix the current terminal, as the
  installer's last message says:
  ```sh
  . "$HOME/.cargo/env"
  ```
- **Still not found?** Check that Rust's folder is on your PATH:
  - macOS and Linux: `echo $PATH` should include `.cargo/bin`.
  - Windows: `echo %PATH%` (Command Prompt) or `echo $env:Path`
    (PowerShell) should include `.cargo\bin`.
- **Installed Rust with Homebrew?** Add the PATH line from
  [Alternative: Homebrew](#alternative-homebrew), then open a new
  terminal.

## 3. Install RustRover

RustRover is JetBrains' editor for Rust. It's free for non-commercial
use, which is the default when you install it.

1. Download it from <https://www.jetbrains.com/rust/>.
   Or install it with the [JetBrains Toolbox App](https://www.jetbrains.com/toolbox-app/)
   (macOS, Windows, Linux), which also keeps RustRover up to date.
2. Install and open it.
3. If it was already open while you installed Rust, quit it and open it
   again so it finds Rust.

## Keeping Rust up to date

```sh
rustup update
```

To remove Rust completely: `rustup self uninstall`.

## Sources

- The Rust Book, [Installation](https://doc.rust-lang.org/book/ch01-01-installation.html)
- rustup docs, [Installation](https://rust-lang.github.io/rustup/installation/index.html)
  and [Windows MSVC](https://rust-lang.github.io/rustup/installation/windows-msvc.html)
