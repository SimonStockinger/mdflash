# mdflash
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

> **md** 'Markdown' **flash** 'Flashcards'
---
A terminal app for learning with flashcards written in plain Markdown files: browse a folder of decks, flip through questions and answers, shuffle them, and read formulas written in LaTeX as Unicode.

**Author:** [Simon Stockinger](https://github.com/simonstockinger)

---

## Contents
- [Overview](#overview)
- [Features](#features)
- [Installation](#installation)
- [Usage](#usage)
- [Releases](#releases)
- [Documentation](#documentation)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [Acknowledgements](#acknowledgements)
- [License](#license)

## Overview
Flashcards are Markdown files.

```markdown
---
deck: Rust Basics
tags:
  - rust
---

# Rust Basics

Which keyword declares an immutable variable?::`let`

Ownership:::Every value has exactly one owner

What does the `?` operator do?
?
- Returns the value of `Ok(T)`
- Returns early with `Err(E)`

Rust stores fixed-size data on the ==stack== and growable data on the ==heap==.

When is $f: \mathbb{R} \to \mathbb{R}$ continuous in $x_0$?::$\forall \varepsilon > 0 \ \exists \delta > 0$ …
```

## Features
### Flashcards

| Feature | Description |
|---------|-------------|
| **Single-line cards** | `Question::Answer` |
| **Reversed cards** | `Term:::Definition` creates a card in both directions |
| **Multi-line cards** | A question, a line with only `?`, then an answer of any length (lists, code blocks, formulas) |
| **Cloze deletions** | `Text with a ==gap==` — several gaps per line, also inside formulas |
| **Frontmatter** | Deck title (`deck:`) and tags from YAML frontmatter; the file name is used as the fallback title |

### Rendering

| Feature | Description |
|---------|-------------|
| **Markdown** | Bold, italic, strikethrough, inline code, fenced code blocks, backslash escapes |
| **LaTeX** | `$inline$` and `$$block$$` math converted to Unicode: Greek letters, operators, arrows, number sets, fractions, roots, sub- and superscripts, accents, matrices |
| **Safe parsing** | `::` inside code or math (e.g. `` `Vec::new()` ``) does not split a card; `$5 and $10` stays text; `a == b` is not a gap |
| **Themes** | Plain text styles by default, optional color palette with `--color` |
| **Background** | Dark grey background by default; `--transparent` keeps the terminal's own background |

### Studying

| Feature | Description |
|---------|-------------|
| **Directory browser** | Folders and decks with title and card count; open decks and switch folders without leaving the app |
| **Shuffle** | Random card order with `--shuffle` or the `s` key; the deck file is never changed |
| **Continue where you left off** | `mdflash` without a path reopens the last deck you studied |

## Installation
**Prerequisites:**
- A terminal with Unicode support (for math symbols and box drawing)
- For installing with Cargo or building from source: a recent stable Rust toolchain (the crate uses edition 2024) — install via [rustup](https://rustup.rs/)

### Pre-built Binary
Download the archive for your platform from the [releases page](#releases), extract it and put `mdflash` (or `mdflash.exe`) somewhere on your `PATH`.

### Cargo

```bash
cargo install --git https://github.com/SimonStockinger/mdFlash
```

mdflash is not yet published on crates.io or in other package managers.

## Usage

```bash
mdflash                    # continue with the last opened deck
mdflash .                  # open the current directory
mdflash path/to/decks/     # open a directory
mdflash path/to/deck.md    # open a deck directly
mdflash -s deck.md         # shuffle the cards
mdflash -c decks/          # use colors
mdflash -t decks/          # keep the terminal's background
mdflash -sct decks/        # short options can be combined
mdflash --help             # show all options
```

| Option | Description |
|--------|-------------|
| `-s`, `--shuffle` | Show the cards of each deck in random order |
| `-c`, `--color` | Use colors (default: plain text styles only) |
| `-t`, `--transparent` | Keep the terminal's background (default: dark grey) |
| `-h`, `--help` | Print the help |

### Last Opened Deck
mdflash remembers the last deck you opened. Running `mdflash` without a path opens that deck again; `Esc` then leads to its folder. If no deck was saved yet or the file no longer exists, the current directory is opened instead. Pass a path (e.g. `mdflash .`) to open something else.

The deck path is stored as plain text in a file named `last_deck`:

| Platform | Location |
|----------|----------|
| Linux | `$XDG_STATE_HOME/mdflash/last_deck` (usually `~/.local/state/mdflash/last_deck`) |
| macOS | `~/Library/Application Support/mdflash/last_deck` |
| Windows | `%LOCALAPPDATA%\mdflash\last_deck` |

Delete the file to make mdflash forget the deck.

### Keys
<details>
<summary><strong>Directory browser</strong></summary>

| Key | Action |
|-----|--------|
| `j` / `k` or `↓` / `↑` | Move down/up |
| `g` / `G` or `Home` / `End` | Jump to first/last entry |
| `Enter` / `l` / `→` | Open deck or folder |
| `Backspace` / `h` / `←` | Go to the parent folder |
| `s` | Toggle shuffle |
| `q` / `Esc` | Quit |

</details>

<details>
<summary><strong>Deck</strong></summary>

| Key | Action |
|-----|--------|
| `Space` / `Enter` | Show/hide the answer |
| `j` / `n` / `→` | Next card |
| `k` / `b` / `←` | Previous card |
| `↓` / `↑` | Scroll the card |
| `s` | Toggle shuffle (restarts the deck) |
| `Esc` / `Backspace` | Back to the directory (quits if the deck was opened directly with `mdflash deck.md`) |
| `q` | Quit |

</details>

## Releases
### Pre-built Binaries
Download from the [releases page](https://github.com/SimonStockinger/mdFlash/releases).

| Platform | Archive |
|----------|---------|
| Linux x86_64 | `mdflash-v<version>-x86_64-unknown-linux-musl.tar.gz` |
| Linux ARM64 | `mdflash-v<version>-aarch64-unknown-linux-musl.tar.gz` |
| macOS x86_64 | `mdflash-v<version>-x86_64-apple-darwin.tar.gz` |
| macOS ARM64 (Apple Silicon) | `mdflash-v<version>-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `mdflash-v<version>-x86_64-pc-windows-msvc.zip` |

Each archive contains the binary, this README and the license. The Linux binaries are statically linked and run on any distribution. `SHA256SUMS.txt` lists the checksums of all archives:

```bash
sha256sum -c SHA256SUMS.txt --ignore-missing
```

**macOS:** the binaries are not signed or notarized. If macOS blocks the first start, remove the quarantine flag:

```bash
xattr -d com.apple.quarantine ./mdflash
```

### Creating a Release
Releases are built by [GitHub Actions](.github/workflows/release.yml):

1. Set the new `version` in `Cargo.toml` and commit it.
2. Tag the commit with the same version and push the tag:
   ```bash
   git tag v0.1.0
   git push origin v0.1.0
   ```
3. The workflow runs formatting, lint and test checks, builds all platforms and publishes the release with generated release notes. It fails if the tag does not match the version in `Cargo.toml`.

Running the workflow manually from the Actions tab builds all binaries as downloadable artifacts without publishing a release.

### Building from Source

```bash
git clone https://github.com/SimonStockinger/mdFlash.git
cd mdFlash
cargo build --release
```

The binary is written to `target/release/mdflash`.

## Documentation
### Flashcard Format
The full syntax is described in the [Markdown Flashcard Format Guide](markdown_flashcard_format_guide_en.md). In short:

| Card type | Syntax |
|-----------|--------|
| Single-line | `Question::Answer` |
| Reversed | `Term:::Definition` |
| Multi-line | `Question` ⏎ `?` ⏎ `Answer…` |
| Cloze | `Text ==gap== text` |

Notes:
- A multi-line answer ends at the next heading, blockquote or card.
- Headings, blockquotes (`>`), tables and code blocks outside of cards are ignored.
- Write `::`, `==` or `$` inside backticks or escape them (`\:`, `\=`, `\$`) to use them literally.
- Supported frontmatter keys are `deck` and `tags`; other keys are allowed and ignored.

### Repository Structure

```
mdflash/
├── src/
│   ├── main.rs                  # Entry point and event loop
│   ├── lib.rs                   # Library root
│   ├── cli.rs                   # Command line options
│   ├── app.rs                   # App state and key handling
│   ├── model.rs                 # Deck and card types
│   ├── directory.rs             # Directory listing
│   ├── shuffle.rs               # Random number generator and shuffle
│   ├── theme.rs                 # Plain and color styles
│   ├── parsing/
│   │   ├── parse_markdown.rs    # Deck parser and Markdown renderer
│   │   └── parse_latex.rs       # LaTeX → Unicode converter
│   └── rendering/
│       └── views.rs             # Directory and card views
├── tests/                       # Integration tests
├── .github/workflows/           # Release builds
├── test_directory/              # Sample decks
└── markdown_flashcard_format_guide_en.md
```

### Architecture

```
 .md file ──► parse_markdown_deck ──► CardDeck ──► App ──► views::render ──► terminal
                                                    ▲
 key events ────────────────────────────────────────┘
```

- **Parsing** reads the frontmatter and turns the Markdown body into a `CardDeck` of `FlashCard`s.
- **App** holds all state (current screen, folder, deck, card order, answer visibility) and handles keys. It does not draw anything, which keeps it testable.
- **Views** draw the state with [Ratatui](https://ratatui.rs/). Card text is rendered by the Markdown renderer, which converts LaTeX on the fly; all styles come from the `Theme`.

### Tests

```bash
cargo test                        # all tests
cargo test --test parse_markdown  # one test file
cargo test cloze                  # all tests whose name contains "cloze"
```

## Roadmap
**Completed**
- [x] Single-line, reversed, multi-line and cloze cards
- [x] Markdown and LaTeX rendering
- [x] Directory browser
- [x] Shuffle mode
- [x] Plain and color themes
- [x] Pre-built release binaries

**Planned**
- [ ] Scrolling that stops at the end of a card
- [ ] Help overlay and tags in the header
- [ ] Remember the last opened directory

## Contributing
Issues and pull requests are welcome. Before opening a pull request, please run:

```bash
cargo fmt
cargo clippy --all-targets
cargo test
```

### Contact
Please use [GitHub Issues](https://github.com/SimonStockinger/mdFlash/issues) for bugs, questions and ideas.

## Acknowledgements
[![Built With Ratatui](https://img.shields.io/badge/Built_With_Ratatui-000?logo=ratatui&logoColor=fff)](https://ratatui.rs/)

Also built with [crossterm](https://github.com/crossterm-rs/crossterm) and [color-eyre](https://github.com/eyre-rs/color-eyre).

## License
Copyright (c) 2026 Simon Stockinger. Licensed under the MIT License, see [LICENSE](LICENSE) for details.
