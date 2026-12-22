use crate::hack::HackInstruction;
use crate::parser::{Command, Parser, Segment};

pub struct Translator {}

impl Translator {
    pub fn from_parser(source: &Parser) -> Vec<HackInstruction> {
        let mut hack_commands = vec![
            HackInstruction::A(256.to_string()),
            HackInstruction::C {
                dest: Some("D".to_string()),
                comp: "A".to_string(),
                jump: None,
            },
            HackInstruction::A("R0".to_string()),
            HackInstruction::C {
                dest: Some("M".to_string()),
                comp: "D".to_string(),
                jump: None,
            },
        ];

        for c in source {
            hack_commands.append(&mut Self::translate(c));
        }

        hack_commands.append(&mut vec![
            HackInstruction::L("END".to_string()),
            HackInstruction::A("END".to_string()),
            HackInstruction::C {
                dest: None,
                comp: "0".to_string(),
                jump: Some("JMP".to_string()),
            },
        ]);

        hack_commands
    }

    fn translate(code: &Command) -> Vec<HackInstruction> {
        use HackInstruction::*;

        match code {
            Command::Push { segment, index } => match segment {
                Segment::Constant => vec![
                    A(index.to_string()),
                    C {
                        dest: Some("D".to_string()),
                        comp: "A".to_string(),
                        jump: None,
                    },
                    A("SP".to_string()),
                    C {
                        dest: Some("A".to_string()),
                        comp: "M".to_string(),
                        jump: None,
                    },
                    C {
                        dest: Some("M".to_string()),
                        comp: "D".to_string(),
                        jump: None,
                    },
                    A("SP".to_string()),
                    C {
                        dest: Some("M".to_string()),
                        comp: "M+1".to_string(),
                        jump: None,
                    },
                ],
                _ => unimplemented!(),
            },
            Command::Add => vec![
                A("SP".to_string()),
                C {
                    dest: Some("M".to_string()),
                    comp: "M-1".to_string(),
                    jump: None,
                },
                A("SP".to_string()),
                C {
                    dest: Some("A".to_string()),
                    comp: "M".to_string(),
                    jump: None,
                },
                C {
                    dest: Some("D".to_string()),
                    comp: "M".to_string(),
                    jump: None,
                },
                A("SP".to_string()),
                C {
                    dest: Some("M".to_string()),
                    comp: "M-1".to_string(),
                    jump: None,
                },
                A("SP".to_string()),
                C {
                    dest: Some("A".to_string()),
                    comp: "M".to_string(),
                    jump: None,
                },
                C {
                    dest: Some("M".to_string()),
                    comp: "D+M".to_string(),
                    jump: None,
                },
                A("SP".to_string()),
                C {
                    dest: Some("M".to_string()),
                    comp: "M+1".to_string(),
                    jump: None,
                },
            ],
            _ => unimplemented!(),
        }
    }
}
