# skysh

A minimal Unix shell written in Rust, built for educational purposes — my first systems programming project.

![skysh demo](demo.gif)

## Features

- **Raw-mode line editing** — the shell reads input in raw terminal mode and handles keypresses itself, including left/right arrow keys for cursor movement
- **Command history** — up/down arrows move through previous commands, persisted across sessions in a `.skyhistory` file
- **Built-in commands** — `cd`, `help`, `clear`, `exit`, `clrhistory`
- **Lexing & parsing** — input is lexed into tokens and parsed into a pipeline of commands
- **Pipes and redirection** — supports `|` between commands and `<` for input redirection

## Getting started

Prerequisites: the Rust toolchain (`rustup`).

```sh
cargo build --release
./target/release/skysh
```

Or run directly with `cargo run`.

## Usage

```text
$ skysh
> ls | grep rs
> cat < notes.txt
> cd src
> help
> exit
```

### Built-ins

| Command      | Description                                  |
|--------------|----------------------------------------------|
| `cd <dir>`   | Change the current working directory         |
| `help`       | List the available built-in commands        |
| `clrhistory`| Clear the saved command history              |
| `exit`       | Quit the shell                               |

## How it works

1. The terminal is switched to **raw mode**, so the shell receives every keypress directly and implements its own line editor (cursor movement, history recall).
2. The input line is **lexed** into tokens and **parsed** into a pipeline: a sequence of commands connected by `|` and `<`.
3. The **executor** forks child processes, applies input redirection, and runs built-ins in-process. It also saves previous commands to `.skyhistory`.
4. **Variables** are loaded from a `.skyrc` file on startup.
5. On `exit` (or EOF), the terminal is restored to cooked mode.

## Known limitations

- **Quotes are not handled yet** — `"..."` and `'...'` are treated as literal characters instead of grouping.

## License

MIT, see LICENSE for details.
