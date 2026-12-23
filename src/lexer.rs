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
        if ch == '"' && !is_string {
            tokens.push(Token::QuoteStart);
            is_string = true;
        } else if ch == '"' && is_string {
            tokens.push(Token::QuoteEnd);
            is_string = false;
        }
        if is_string {
            current.push(ch);
        }

        if !is_string {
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