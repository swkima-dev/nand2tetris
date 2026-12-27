use std::fmt;

pub enum HackInstruction {
    A(String),
    C {
        dest: Option<String>,
        comp: String,
        jump: Option<String>,
    },
    L(String),
}

impl fmt::Display for HackInstruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            HackInstruction::A(symbol) => {
                write!(f, "@{}", symbol)
            }
            HackInstruction::C { dest, comp, jump } => {
                let left_side = match dest {
                    Some(dest) => format!("{}=", dest),
                    None => "".to_string(),
                };
                let jump_side = match jump {
                    Some(jump) => format!(";{}", jump),
                    None => "".to_string(),
                };
                write!(f, "{}{}{}", left_side, comp, jump_side)
            }
            HackInstruction::L(symbol) => {
                write!(f, "({})", symbol)
            }
        }
    }
}

pub fn a_inst(symbol: impl Into<String>) -> HackInstruction {
    HackInstruction::A(symbol.into())
}

pub fn assign_inst(dest: &str, comp: &str) -> HackInstruction {
    HackInstruction::C {
        dest: Some(dest.to_string()),
        comp: comp.to_string(),
        jump: None,
    }
}

pub fn jump_inst(comp: &str, jump: &str) -> HackInstruction {
    HackInstruction::C {
        dest: None,
        comp: comp.to_string(),
        jump: Some(jump.to_string()),
    }
}

pub fn l_inst(symbol: impl Into<String>) -> HackInstruction {
    HackInstruction::L(symbol.into())
}
