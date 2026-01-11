use crate::*;

#[derive(Clone, Debug)]
pub enum Condition {
    File(Str),
    Executable(Str),
    Folder(Str),
}

impl Condition {
    pub fn run(&self) -> bool {
        match self {
            Condition::File(x) => x.is_file(),
            Condition::Executable(x) => x.is_exec(),
            Condition::Folder(x) => x.is_folder(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct RunCmd {
    command: Str,
    args: Vec<Str>,
}

impl RunCmd {
    pub fn new(command: Str, args: Vec<Str>) -> Self {
        Self { command, args }
    }
}

impl RunCmd {
    pub fn command(&self) -> &Str {
        &self.command
    }

    pub fn args(&self) -> &Vec<Str> {
        &self.args
    }
}

#[derive(Clone, Debug)]
pub enum Instruction {
    /// Do nothing, e.g. in the case of an empty "else" branch (see [Instruction::If]).
    NoOp,
    /// Exit the program with status code 0
    Exit { code: i32 },
    /// Use a specified builder type to build the project
    Build {
        builder_type: BuilderType,
        run_cmd: RunCmd,
        should_continue: ShouldContinue,
        preconditions: Vec<Condition>,
    },
    /// Just run a command
    Run(RunCmd),
    /// If the condition is met, then execute the first instruction, otherwise the second
    If(Condition, Box<Instruction>, Box<Instruction>),
    /// Suggest something to the user
    Suggest(Str),
    //A sequence of instructions to execute in order
    // Sequence(Vec<Instruction>),
}

impl Instruction {
    //     #[inline]
    //     fn and_then(self, next: Instruction) -> Instruction {
    //         match self {
    //             Instruction::Sequence(mut steps) => {
    //                 steps.push(next);
    //                 Instruction::Sequence(steps)
    //             }
    //             _ => Instruction::Sequence(vec![self, next]),
    //         }
    //     }
    //     #[inline]
    //     fn patch_with_exit(self, should_continue: ShouldContinue) -> Instruction {
    //         if should_continue.yes() {
    //             self
    //         } else {
    //             self.and_then(Instruction::Exit)
    //         }
    //     }

    pub fn is_build(&self) -> bool {
        matches!(
            self,
            Instruction::Build {
                builder_type: _,
                run_cmd: _,
                should_continue: _,
                preconditions: _
            }
        ) || matches!(self, Instruction::If(_, then_instr, else_instr) if then_instr.is_build() || else_instr.is_build())
    }
}

pub fn exec(run_cmd: &RunCmd, should_exit: ShouldExit) -> i32 {
    let mut cmd = std::process::Command::new(run_cmd.command().as_str());

    cmd.args(run_cmd.args().iter().map(|s| s.as_str()));

    log!("Running: {:?}", cmd);
    let status = cmd
        .status()
        .unwrap_or_else(|_| panic!("Could not run {:?}", run_cmd.command()))
        .code()
        .unwrap();

    if should_exit.yes() {
        std::process::exit(status);
    }

    status
}
