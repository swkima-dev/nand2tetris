use crate::hack::{HackInstruction, a_inst, assign_inst, jump_inst, l_inst};
use crate::parser::{Command, Parser, Segment};

struct Translator {
    jump_label_index: u16,
    hack_instructions: Vec<HackInstruction>,
}

impl Translator {
    fn new() -> Self {
        Self {
            jump_label_index: 0,
            hack_instructions: Vec::new(),
        }
    }

    fn translate(&mut self, code: &Command) {
        match code {
            Command::Push { segment, index } => match segment {
                Segment::Constant => {
                    self.push(a_inst(index.to_string()));
                    self.push(assign_inst("D", "A"));
                    self.point_a_to_sp_target();
                    self.push(assign_inst("M", "D"));
                    self.increment_sp();
                }
                _ => unimplemented!(),
            },
            Command::Add => {
                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_sp_target();
                self.push(assign_inst("M", "D+M"));
                self.increment_sp();
            }
            Command::Sub => {
                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_sp_target();
                self.push(assign_inst("M", "M-D"));
                self.increment_sp();
            }
            Command::Neg => {
                self.decrement_sp();
                self.point_a_to_sp_target();
                self.push(assign_inst("M", "-M"));
                self.increment_sp();
            }
            Command::Eq => {
                let label = self.next_branch_label();

                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_sp_target();
                self.push(assign_inst("D", "M-D"));
                self.push(assign_inst("M", "-1"));
                self.push(a_inst(label.clone()));
                self.push(jump_inst("D", "JEQ"));
                self.point_a_to_sp_target();
                self.push(assign_inst("M", "0"));
                self.push(l_inst(label));
                self.increment_sp();
            }
            Command::Gt => {
                let label = self.next_branch_label();

                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_sp_target();
                self.push(assign_inst("D", "M-D"));
                self.push(assign_inst("M", "-1"));
                self.push(a_inst(label.clone()));
                self.push(jump_inst("D", "JGT"));
                self.point_a_to_sp_target();
                self.push(assign_inst("M", "0"));
                self.push(l_inst(label));
                self.increment_sp();
            }
            Command::Lt => {
                let label = self.next_branch_label();

                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_sp_target();
                self.push(assign_inst("D", "M-D"));
                self.push(assign_inst("M", "-1"));
                self.push(a_inst(label.clone()));
                self.push(jump_inst("D", "JLT"));
                self.point_a_to_sp_target();
                self.push(assign_inst("M", "0"));
                self.push(l_inst(label));
                self.increment_sp();
            }
            Command::And => {
                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_sp_target();
                self.push(assign_inst("M", "D&M"));
                self.increment_sp();
            }
            Command::Or => {
                self.pop_to_d();
                self.decrement_sp();
                self.point_a_to_sp_target();
                self.push(assign_inst("M", "D|M"));
                self.increment_sp();
            }
            Command::Not => {
                self.decrement_sp();
                self.point_a_to_sp_target();
                self.push(assign_inst("M", "!M"));
                self.increment_sp();
            }
            _ => unimplemented!(),
        }
    }

    fn pop_to_d(&mut self) {
        self.decrement_sp();
        self.point_a_to_sp_target();
        self.push(assign_inst("D", "M"));
    }

    fn point_a_to_sp_target(&mut self) {
        self.push(a_inst("SP"));
        self.push(assign_inst("A", "M"));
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
        let label = format!("EQ_BRANCH_{}", self.jump_label_index);
        self.jump_label_index += 1;
        label
    }

    fn push(&mut self, instruction: HackInstruction) {
        self.hack_instructions.push(instruction);
    }
}

pub fn translate_all(source: &Parser) -> Vec<HackInstruction> {
    let mut translator = Translator::new();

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
