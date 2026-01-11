use crate::*;

pub struct VM;
impl Default for VM {
    fn default() -> Self {
        Self::new()
    }
}

impl VM {
    pub fn new() -> Self {
        VM {}
    }

    fn run_instruction(&self, instr: &Instruction) -> i32 {
        match instr {
            Instruction::NoOp => 0,
            Instruction::Exit { code } => {
                std::process::exit(*code);
            }
            Instruction::Build {
                builder_type,
                run_cmd,
                should_continue,
                preconditions: _,
            } => {
                log!("Building with {:?}...", builder_type);

                // TODO: do something with the preconditions
                let status = exec(run_cmd, ShouldExit::No);
                log!(
                    "Exit status: {}, should_continue: {:?}",
                    status,
                    should_continue
                );

                if should_continue.no() || status != 0 {
                    std::process::exit(status);
                }

                status
            }
            Instruction::Run(run_cmd) => {
                log!("Running command: {:?}", run_cmd);
                exec(run_cmd, ShouldExit::No)
            }
            Instruction::If(condition, then_instr, else_instr) => {
                if condition.run() {
                    self.run_instruction(then_instr)
                } else {
                    self.run_instruction(else_instr)
                }
            }
            Instruction::Suggest(suggestion) => {
                log!("Suggestion: {}", suggestion);
                0
            }
        }
    }

    pub fn execute_plan(&self, plan: &Plan) {
        for instruction in plan.instructions() {
            self.run_instruction(instruction);
        }
    }
}
