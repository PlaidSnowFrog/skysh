use crate::lexer::Token::{Pipe, RedirIn, RedirOut, Word};

#[derive(Debug, PartialEq)]
pub enum Token {
    Word(String),
    Pipe,
    RedirIn,  // <
    RedirOut, // >
}

fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();

    for ch in input.chars() {
        match ch {
            '|' => tokens.push(Pipe),
            '>' => tokens.push(RedirIn),
            '<' => tokens.push(RedirOut),
            _ => tokens.push(Word(String::from(ch))),
        }
    }

    return tokens
}