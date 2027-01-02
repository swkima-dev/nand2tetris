use std::path::Path;

use crate::hack::{HackInstruction, a_inst, assign_inst, jump_inst, l_inst};
use crate::parser::{Command, Parser, Segment};

const SCRATCH_REGISTERS: [i16; 3] = [13, 14, 15];

struct Translator {
    jump_label_index: u16,
    hack_instructions: Vec<HackInstruction>,
    stem: String,
    current_function: String,
}
impl Translator {
    fn new(file_path: &Path) -> Self {
        let stem = file_path.file_stem().unwrap();
        Self {
            jump_label_index: 0,
            hack_instructions: Vec::new(),
            stem: stem.to_string_lossy().into_owned(),
            current_function: stem.to_string_lossy().into_owned(),
        }
    }

    fn translate(&mut self, code: &Command) {
        match code {
            Command::Push { segment, index } => match segment {
                Segment::Constant => {
                    self.push(a_inst(index.to_string()));
                    self.push(assign_inst("D", "A"));
                    self.point_a_to_symbol("SP");
                    self.push(assign_inst("M", "D"));
                    self.increment_sp();
                }
                Segment::Static => {
                    self.push(a_inst(format!("{}.{}", self.stem, index)));
                    self.push(assign_inst("D", "M"));
                    self.point_a_to_symbol("SP");
                    self.push(assign_inst("M", "D"));
                    self.increment_sp();
                }
                Segment::Argument
                | Segment::Local
                | Segment::This
                | Segment::That
                | Segment::Temp
                | Segment::Pointer => {
                    self.push_from_segment(segment, index);
                }
            },
            Command::Pop { segment, index } => match segment {
                Segment::Constant => unreachable!(),
                Segment::Static => {
                    self.pop_to_d();
                    self.push(a_inst(format!("{}.{}", self.stem, index)));
                    self.push(assign_inst("M", "D"))
                }
                Segment::Argument
                | Segment::Local
                | Segment::This
                | Segment::That
                | Segment::Temp
                | Segment::Pointer => {
                    self.pop_to_segment(segment, index);
                }
            },
            Command::Add => {
                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_symbol("SP");
                self.push(assign_inst("M", "D+M"));
                self.increment_sp();
            }
            Command::Sub => {
                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_symbol("SP");
                self.push(assign_inst("M", "M-D"));
                self.increment_sp();
            }
            Command::Neg => {
                self.decrement_sp();
                self.point_a_to_symbol("SP");
                self.push(assign_inst("M", "-M"));
                self.increment_sp();
            }
            Command::Eq => {
                let label = self.next_branch_label();

                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_symbol("SP");
                self.push(assign_inst("D", "M-D"));
                self.push(assign_inst("M", "-1"));
                self.push(a_inst(label.clone()));
                self.push(jump_inst("D", "JEQ"));
                self.point_a_to_symbol("SP");
                self.push(assign_inst("M", "0"));
                self.push(l_inst(label));
                self.increment_sp();
            }
            Command::Gt => {
                let label = self.next_branch_label();

                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_symbol("SP");
                self.push(assign_inst("D", "M-D"));
                self.push(assign_inst("M", "-1"));
                self.push(a_inst(label.clone()));
                self.push(jump_inst("D", "JGT"));
                self.point_a_to_symbol("SP");
                self.push(assign_inst("M", "0"));
                self.push(l_inst(label));
                self.increment_sp();
            }
            Command::Lt => {
                let label = self.next_branch_label();

                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_symbol("SP");
                self.push(assign_inst("D", "M-D"));
                self.push(assign_inst("M", "-1"));
                self.push(a_inst(label.clone()));
                self.push(jump_inst("D", "JLT"));
                self.point_a_to_symbol("SP");
                self.push(assign_inst("M", "0"));
                self.push(l_inst(label));
                self.increment_sp();
            }
            Command::And => {
                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_symbol("SP");
                self.push(assign_inst("M", "D&M"));
                self.increment_sp();
            }
            Command::Or => {
                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_symbol("SP");
                self.push(assign_inst("M", "D|M"));
                self.increment_sp();
            }
            Command::Not => {
                self.decrement_sp();
                self.point_a_to_symbol("SP");
                self.push(assign_inst("M", "!M"));
                self.increment_sp();
            }
            Command::Label(label) => self.push(l_inst(self.label_to_symbol(label))),
            Command::Goto(label) => {
                self.push(a_inst(self.label_to_symbol(label)));
                self.push(jump_inst("0", "JMP"));
            }
            Command::IfGoto(label) => {
                self.pop_to_d();
                self.push(a_inst(self.label_to_symbol(label)));
                self.push(jump_inst("D", "JNE"));
            }
        }
    }

    fn pop_to_d(&mut self) {
        self.decrement_sp();
        self.point_a_to_symbol("SP");
        self.push(assign_inst("D", "M"));
    }

    fn point_a_to_symbol(&mut self, symbol: impl Into<String>) {
        self.push(a_inst(symbol));
        self.push(assign_inst("A", "M"))
    }

    fn increment_sp(&mut self) {
        self.push(a_inst("SP"));
        self.push(assign_inst("M", "M+1"));
    }

    fn decrement_sp(&mut self) {
        self.push(a_inst("SP"));
        self.push(assign_inst("M", "M-1"));
    }

    fn next_branch_label(&mut self) -> String {
        let label = format!("COMPARE_END_{}", self.jump_label_index);
        self.jump_label_index += 1;
        label
    }
    fn push_from_segment(&mut self, symbol: &Segment, index: &u16) {
        let base_address_label = match symbol {
            Segment::Constant => unreachable!(),
            Segment::Argument => "ARG",
            Segment::Local => "LCL",
            Segment::This => "THIS",
            Segment::That => "THAT",
            Segment::Temp => "5",
            Segment::Pointer => "3",
            _ => unreachable!(),
        };

        self.push(a_inst(base_address_label));
        if *symbol == Segment::Temp || *symbol == Segment::Pointer {
            self.push(assign_inst("D", "A"))
        } else {
            self.push(assign_inst("D", "M"));
        }
        self.push(a_inst(index.to_string()));
        self.push(assign_inst("A", "D+A"));
        self.push(assign_inst("D", "M"));
        self.point_a_to_symbol("SP");
        self.push(assign_inst("M", "D"));
        self.increment_sp();
    }

    fn pop_to_segment(&mut self, symbol: &Segment, index: &u16) {
        let base_address_label = match symbol {
            Segment::Argument => "ARG",
            Segment::Local => "LCL",
            Segment::This => "THIS",
            Segment::That => "THAT",
            Segment::Temp => "5",
            Segment::Pointer => "3",
            _ => unreachable!(),
        };

        self.push(a_inst(base_address_label));
        if *symbol == Segment::Temp || *symbol == Segment::Pointer {
            self.push(assign_inst("D", "A"))
        } else {
            self.push(assign_inst("D", "M"));
        }
        self.push(a_inst(index.to_string()));
        self.push(assign_inst("D", "D+A"));
        self.push(a_inst(SCRATCH_REGISTERS[0].to_string()));
        self.push(assign_inst("M", "D"));
        self.pop_to_d();
        self.push(a_inst(SCRATCH_REGISTERS[0].to_string()));
        self.push(assign_inst("A", "M"));
        self.push(assign_inst("M", "D"));
    }

    fn push(&mut self, instruction: HackInstruction) {
        self.hack_instructions.push(instruction);
    }

    fn label_to_symbol(&self, label: &str) -> String {
        format!("{}.{}${}", self.stem, self.current_function, label)
    }
}

pub fn translate_all(file_path: &Path, source: &Parser) -> Vec<HackInstruction> {
    let mut translator = Translator::new(file_path);

    translator.push(a_inst("256"));
    translator.push(assign_inst("D", "A"));
    translator.push(a_inst("R0"));
    translator.push(assign_inst("M", "D"));

    for command in source {
        translator.translate(command);
    }

    translator.push(l_inst("END"));
    translator.push(a_inst("END"));
    translator.push(jump_inst("0", "JMP"));

    translator.hack_instructions
}
