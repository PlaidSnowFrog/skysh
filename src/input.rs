use std::{env, fs, vec};
use std::io::{self, Write};
use crossterm::terminal::Clear;
use crossterm::{event::{self, Event, KeyCode, KeyEventKind, KeyModifiers}, queue, terminal::{disable_raw_mode, enable_raw_mode}};
use crossterm::cursor::{MoveLeft, MoveRight, MoveToColumn};

pub enum Input {
    Line(Vec<String>), // user pressed Enter; line already split into tokens
    Interrupt,         // Ctrl+C
    Eof,               // Ctrl+D on empty line
}

pub fn prompt() -> io::Result<Input> {
    print!("{:?} > ", env::current_dir().unwrap().to_str().unwrap());
    io::stdout().flush()?;

    enable_raw_mode()?;
    let result = read_keys();
    disable_raw_mode()?; // always restore the terminal, even if reading failed
    print!("\r\n");
    result
}

fn get_prompt_length() -> usize {
    let prompt = format!("{:?} > ", env::current_dir().unwrap().to_str().unwrap());
    return prompt.len()
}

fn read_keys() -> io::Result<Input> {
    let mut buf = String::new();
    let mut out = io::stdout();
    let mut cursor = 0;
    let history = read_history()?;
    let mut history_idx: u32 = 0;

    loop {
        let Event::Key(key) = event::read()? else { continue };
        if key.kind != KeyEventKind::Press { continue; }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        match key.code {
            KeyCode::Char('c') if ctrl => return Ok(Input::Interrupt),
            KeyCode::Char('d') if ctrl && buf.is_empty() => return Ok(Input::Eof),
            KeyCode::Enter => {
                let tokens = buf.split_whitespace().map(String::from).collect();
                return Ok(Input::Line(tokens));
            }
            KeyCode::Left => {
                if cursor > 0 {
                    cursor -= 1;
                    queue!(out, MoveLeft(1));
                }
            }
            KeyCode::Right => {
                if cursor < buf.len() {
                    cursor += 1;
                    queue!(out, MoveRight(1));
                }
            }
            KeyCode::Up => {
                if history_idx < history.len() as u32 {
                  history_idx += 1;
                  let entry = history[history_idx as usize - 1].clone();
                     queue!(out,
                     MoveToColumn(get_prompt_length() as u16),
                     Clear(crossterm::terminal::ClearType::UntilNewLine),
                    );
                 write!(out, "{}", entry)?;
                 buf = entry;
                 cursor = buf.len()

                }
            }
            KeyCode::Down => {
                if history_idx > 1 {
                    history_idx -= 1;
                    let entry = history[history_idx as usize - 1].clone();
                    queue!(out,
                        MoveToColumn(get_prompt_length() as u16),
                        Clear(crossterm::terminal::ClearType::UntilNewLine),
                    );
                    write!(out, "{}", entry)?;
                    buf = entry;
                    cursor = buf.len()
                }
                else {
                    queue!(out,
                        MoveToColumn(get_prompt_length() as u16),
                        Clear(crossterm::terminal::ClearType::UntilNewLine),
                    );
                    buf = "".to_string();
                    cursor = buf.len();
                }
            }
            KeyCode::Backspace => {
                if buf.pop().is_some() {
                    write!(out, "\x08 \x08")?; // move back, erase char, move back
                }
                if cursor > 0 {
                    cursor -= 1;
                }
            }
            KeyCode::Char(c) if !ctrl => {
                buf.insert(cursor, c);
                write!(out, "{c}")?; 
                if cursor < buf.len() {
                    cursor += 1;
                }
            }
            _ => {}
        }
        out.flush()?;
    }
}

pub fn read_history() -> io::Result<Vec<String>> {
    let mut path = env::home_dir()
        .expect("unable to get home directory");
    path.push(".skyhistory");

    let contents = std::fs::read_to_string(path)?;
    Ok(contents.lines().map(str::to_owned).collect())
}