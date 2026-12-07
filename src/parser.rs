use crate::lexer::Token;

#[derive(Debug, Default)]
struct Command {
    args: Vec<String>,
    stdin: Option<String>,
    stdout: Option<String>
}
type Pipeline = Vec<Command>;

fn parse_tokens(input: Vec<Token>) -> Pipeline {
    let mut command: Pipeline = vec![];
    let mut current = Command::default();

    for token in input {
        match token {
            Token::Word(arg) => {current.args.push(arg.to_string());},
            Token::Pipe => {command.push(std::mem::take(&mut current));},
            Token::RedirIn => {},
            Token::RedirOut => {},
        }
    }
    command.push(current);
    return command;

}