use crate::lexer::Token;

#[derive(Debug, Default, Clone)]
pub struct Command {
    pub(crate) args: Vec<String>,
    pub(crate) stdin: Option<String>,
    pub(crate) stdout: Option<String>
}
pub type Pipeline = Vec<Command>;

pub(crate) fn parse_tokens(input: Vec<Token>) -> Pipeline {
    let mut pipeline: Pipeline = vec![];
    let mut current = Command::default();
    let mut iter = input.into_iter();

    let mut is_string = false;
    while let Some(token) = iter.next() {
        match token {
            Token::QuoteStart => is_string = true,
            Token::QuoteEnd => is_string = false,
            Token::Word(arg) => current.args.push(arg),
            Token::Pipe if !is_string => pipeline.push(std::mem::take(&mut current)),
            Token::RedirIn if !is_string => {
                if let Some(Token::Word(f)) = iter.next() { current.stdin = Some(f) }
            }
            Token::RedirOut if !is_string => {
                if let Some(Token::Word(f)) = iter.next() { current.stdout = Some(f) }
            }
            _ => {}
        }
    }
    pipeline.push(current);
    pipeline
}