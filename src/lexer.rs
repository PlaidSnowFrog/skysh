use crate::lexer::Token::{Pipe, RedirIn, RedirOut, Word};

#[derive(Debug, PartialEq)]
pub enum Token {
    Word(String),
    Pipe,
    RedirIn,  // <
    RedirOut, // >
    QuoteStart,
    QuoteEnd,
}

pub(crate) fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut is_string = false;

    for ch in input.chars() {
        if ch == '"' {
            if is_string {
                flush(&mut current, &mut tokens);
                tokens.push(Token::QuoteEnd);
                is_string = false;
            } else {
                flush(&mut current, &mut tokens);
                tokens.push(Token::QuoteStart);
                is_string = true;
            }
            continue;
        }

        if is_string {
            current.push(ch);
        } else {
            match ch {
                ' ' | '\t' => flush(&mut current, &mut tokens),
                '|' => { flush(&mut current, &mut tokens); tokens.push(Pipe); }
                '<' => { flush(&mut current, &mut tokens); tokens.push(RedirIn); }
                '>' => { flush(&mut current, &mut tokens); tokens.push(RedirOut); }
                _ => current.push(ch),
            }
        }
    }
    flush(&mut current, &mut tokens);
    tokens
}

fn flush(current: &mut String, tokens: &mut Vec<Token>) {
    if !current.is_empty() {
        tokens.push(Word(std::mem::take(current)));
    }
}