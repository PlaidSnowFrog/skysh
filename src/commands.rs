use std::collections::HashMap;
use std::fs::{write, File, OpenOptions};
use std::{env, fs};
use std::io::{Error, Write};
use std::os::unix::process::CommandExt;
use std::process::{exit, Command, Stdio, ChildStdout};
use crate::input::read_history;
use crate::parser::Pipeline;

pub fn handle_command(pipeline: Pipeline) {
    if pipeline.len() > 1 {
        run_pipeline(pipeline.clone());
        let _ = write_to_history(pipeline.clone());
        return
    }

    let Some(cmd) = pipeline.clone().into_iter().next() else { return };
    if cmd.args.is_empty() { return; }
    let input = cmd.args;
    
    let mut variables = HashMap::new();
    let config_lines = read_config_lines();
    let mut it = config_lines.iter().peekable();

    // Handle PATH
    variables.insert("PATH".to_string(), env::var("PATH").unwrap());


    // Handle skyrc
    while let (Some(key), Some(value)) = (it.next(), it.next()) {
        variables.insert(key.to_string(), value.to_string());
    }

    // Handle other variables
    if input[0].as_str().chars().nth(0).unwrap() == '$' {
        variables.insert(input[1].to_string(), input[0].as_str().trim_start().to_string());
    }



    match input[0].as_str() {
        "cd" => {
            // Check if a directory was provided
            if input.len() >= 2 {
                if let Err(e) = env::set_current_dir(&input[1]) {
                    eprintln!("Could not change working directory: {}", e);
                }
            } else {
                match env::home_dir() {
                    Some(home) => if let Err(e) = env::set_current_dir(home) {
                        eprintln!("{}", e);
                    },
                    None => eprintln!("HOME not set"),
                }
            }
        }
        "exit" => {
            // Check if an exit code was provided
            if input.len() >= 2 {
                exit(input[1].parse::<i32>().unwrap_or_else(|_| {
                    eprintln!("skysh: exit: {}: numeric argument required", input[1]);
                    2
                }));
            } else {
                // exit with code 0
                exit(0);
            }
        }
        "history" => {
            for line in read_history() {
                println!("line")
            }
        }
        "clrhistory" => {
            clear_history();
            println!("History cleared");
        }
        "help" => {
            println!("Commands:");
            println!("  cd <directory> | change working directory");
            println!("  exit <code>    | exit the program with exit code <code> or 0 \
            if not provided");
            println!("  history        | print command history");
            println!("  clrhistory     | clear command history");
        }
       _ => {
           let mut proc = Command::new(&input[0]);
           proc.args(&input[1..])
               .envs(&variables)
               .env("SHELL", env::current_exe().expect("Could not get shell executable path"));
           if let Some(path) = cmd.stdin {
               match File::open(&path) {
                   Ok(f) => { proc.stdin(Stdio::from(f)); }
                   Err(e) => { eprintln!("skysh: {}: {}", path, e); return; }
               }
           }
           if let Some(path) = cmd.stdout {
               match File::create(&path) {
                   Ok(f) => { proc.stdout(Stdio::from(f)); }
                   Err(e) => { eprintln!("skysh: {}: {}", path, e); return; }
               }
           }
           match proc.status()
           {
               Ok(status) => { let _ = write_to_history(pipeline.clone()); }
               Err(e) => eprintln!("skysh: {}: {}", input[0], e),
           }
       },
    }
}

fn read_config_lines() -> Vec<String> {
    let mut path = env::home_dir()
        .expect("Unable to get home directory");
    path.push(".skyrc");

    let raw = fs::read_to_string(path)
        .expect("Unable to read config file");

    raw.lines().map(|line| line.to_string()).collect()
}

fn write_to_history(input: Pipeline) -> Result<(), Error> {
    let mut path = env::home_dir()
        .expect("unable to get home directory");
    path.push(".skyhistory");

    let filename = path.as_os_str().to_str().unwrap().to_string();

    let mut file = File::options()
        .read(true)
        .append(true)
        .create(true)
        .open(filename)?;

    for (idx, i) in input.iter().enumerate() {
        if idx > 0 {
            write!(file, " | ").expect("Unable to write to file");
        }
        write!(file, "{}", i.args.join(" ")).expect("Unable to write to file");
    }

    write!(file, "\n").expect("Unable to write new line to file");

    Ok(())
}

fn clear_history() -> Result<(), Error> {
    let mut path = env::home_dir()
        .expect("unable to get home directory");
    path.push(".skyhistory");

    write(path, "\n").expect("Unable to write to file");
    Ok(())
}

fn run_pipeline(pipeline: Pipeline) {
    let mut prev_out: Option<ChildStdout> = None;
    let mut children: Vec<_> = vec![];
    let last = pipeline.len() - 1;

    for (i, cmd) in pipeline.into_iter().enumerate() {
        let mut proc = Command::new(&cmd.args[0]);
        proc.args(&cmd.args[1..]);
        if let Some(out) = prev_out.take() { proc.stdin(out); }

        // Input Redirection
        if let Some(path) = cmd.stdin {
            match File::open(&path) {
                Ok(f) => { proc.stdin(Stdio::from(f)); }
                Err(e) => { eprintln!("skysh: {}: {}", path, e); return; }
            }
        }
        // Output Redirection
        if let Some(path) = cmd.stdout {
            match File::create(&path) {
                Ok(f) => { proc.stdout(Stdio::from(f)); }
                Err(e) => { eprintln!("skysh: {}: {}", path, e); return; }
            }
        }

        if i < last { proc.stdout(Stdio::piped()); }

        match proc.spawn() {
            Ok(mut child) => { prev_out = child.stdout.take(); children.push(child); }
            Err(e) => { eprintln!("skysh: {}: {}", cmd.args[0], e); return; }
        }
    }
    for mut c in children { let _ = c.wait(); }
}