use std::{io::BufRead, str::FromStr};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Segment {
    Argument,
    Local,
    Static,
    Constant,
    This,
    That,
    Pointer,
    Temp,
}

impl FromStr for Segment {
    type Err = CommandParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "argument" => Ok(Self::Argument),
            "local" => Ok(Self::Local),
            "static" => Ok(Self::Static),
            "constant" => Ok(Self::Constant),
            "this" => Ok(Self::This),
            "that" => Ok(Self::That),
            "pointer" => Ok(Self::Pointer),
            "temp" => Ok(Self::Temp),
            _ => Err(CommandParseError::InvalidSegment(s.to_string())),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    // stack operations
    Push { segment: Segment, index: u16 },
    Pop { segment: Segment, index: u16 },
    // arithmetic operations
    Add,
    Sub,
    Neg,
    Eq,
    Gt,
    Lt,
    And,
    Or,
    Not,
    Label(String),
    Goto(String),
    IfGoto(String),
}

impl Command {
    fn parse_index(s: &str) -> Result<u16, CommandParseError> {
        match s.parse::<u16>() {
            Ok(n) => Ok(n),
            Err(_) => Err(CommandParseError::InvalidIndex),
        }
    }
}

impl FromStr for Command {
    type Err = CommandParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let splitted: Vec<&str> = s.split_whitespace().collect();
        Ok(match splitted.as_slice() {
            ["push", segment, index] => Command::Push {
                segment: segment.parse()?,
                index: Command::parse_index(index)?,
            },
            ["pop", segment, index] => Command::Pop {
                segment: segment.parse()?,
                index: Command::parse_index(index)?,
            },
            ["add"] => Command::Add,
            ["sub"] => Command::Sub,
            ["neg"] => Command::Neg,
            ["eq"] => Command::Eq,
            ["gt"] => Command::Gt,
            ["lt"] => Command::Lt,
            ["and"] => Command::And,
            ["or"] => Command::Or,
            ["not"] => Command::Not,
            ["label", label] => Command::Label(label.to_string()),
            ["goto", label] => Command::Goto(label.to_string()),
            ["if-goto", label] => Command::IfGoto(label.to_string()),
            _ => return Err(CommandParseError::InvalidCommand),
        })
    }
}

pub struct Parser {
    commands: Vec<Command>,
}

impl Parser {
    pub fn from_reader(reader: impl BufRead) -> Result<Self, CommandParseError> {
        let mut commands = Vec::new();

        for line in reader.lines() {
            let item = Self::parse(&line?)?;
            match item {
                Some(command) => {
                    commands.push(command);
                }
                None => {
                    continue;
                }
            }
        }

        Ok(Self { commands })
    }

    fn parse(line: &str) -> Result<Option<Command>, CommandParseError> {
        if line.trim().starts_with("//") {
            return Ok(None);
        }
        if line.trim().is_empty() {
            return Ok(None);
        }
        let parsed = line
            .split_once("//")
            .map_or(line, |(before, _)| before)
            .trim()
            .parse();
        match parsed {
            Ok(command) => Ok(Some(command)),
            Err(e) => Err(e),
        }
    }
}

impl<'a> IntoIterator for &'a Parser {
    type Item = &'a Command;
    type IntoIter = std::slice::Iter<'a, Command>;

    fn into_iter(self) -> Self::IntoIter {
        self.commands.iter()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CommandParseError {
    #[error("failed to read source file: {0}")]
    IoError(#[from] std::io::Error),
    #[error("invalid command")]
    InvalidCommand,
    #[error("invalid segment: {0}")]
    InvalidSegment(String),
    #[error("invalid index")]
    InvalidIndex,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_str(src: &str) -> Result<Vec<Command>, CommandParseError> {
        Parser::from_reader(src.as_bytes()).map(|p| (&p).into_iter().cloned().collect())
    }

    #[test]
    fn parses_simple_add() {
        let actual = parse_str(include_str!("../tests/SimpleAdd.vm")).unwrap();
        assert_eq!(
            actual,
            vec![
                Command::Push {
                    segment: Segment::Constant,
                    index: 7
                },
                Command::Push {
                    segment: Segment::Constant,
                    index: 8
                },
                Command::Add,
            ]
        );
    }

    #[test]
    fn skips_comments_and_blank_lines() {
        let actual = parse_str("// comment\n\n   \nadd").unwrap();
        assert_eq!(actual, vec![Command::Add]);
    }

    #[test]
    fn rejects_unknown_segment() {
        assert!(matches!(
            parse_str("push foo 1"),
            Err(CommandParseError::InvalidSegment(s)) if s == "foo"
        ));
    }

    #[test]
    fn rejects_invalid_index() {
        for src in [
            "push constant abc",
            "push constant -1",
            "push constant 65536",
        ] {
            assert!(
                matches!(parse_str(src), Err(CommandParseError::InvalidIndex)),
                "input: {src}"
            );
        }
    }

    #[test]
    fn rejects_invalid_command() {
        for src in ["foo", "push constant", "add 1"] {
            assert!(
                matches!(parse_str(src), Err(CommandParseError::InvalidCommand)),
                "input: {src}"
            );
        }
    }
}
