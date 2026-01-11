use crate::builder::*;
use crate::consts::*;
use crate::instruction::*;
use crate::{ShouldContinue, Str};
use shellme::{FileAPI, HasStr, HasStrVec};

#[derive(Clone, Debug)]
pub enum Discovery {
    File(Str),
    Executable(Str),
    Folder(Str),
}

#[derive(Clone, Debug)]
pub struct Plan {
    discoveries: Vec<Discovery>,
    instructions: Vec<Instruction>,
}

impl Default for Plan {
    fn default() -> Self {
        Self::new()
    }
}

impl Plan {
    pub fn new() -> Self {
        Self {
            discoveries: vec![],
            instructions: vec![],
        }
    }

    pub fn discoveries(&self) -> &Vec<Discovery> {
        &self.discoveries
    }

    pub fn instructions(&self) -> &Vec<Instruction> {
        &self.instructions
    }
}

impl Plan {
    pub fn has_discoveries(&self) -> bool {
        !self.discoveries.is_empty()
    }

    pub fn has_instructions(&self) -> bool {
        !self.instructions.is_empty()
    }

    pub fn has_builders(&self) -> bool {
        self.instructions.iter().any(|instr| {
            matches!(
                instr,
                Instruction::Build {
                    builder_type: _,
                    run_cmd: _,
                    should_continue: _,
                    preconditions: _
                }
            )
        })
    }
}

impl Plan {
    pub fn discover_file<S: AsRef<str>>(&mut self, file: S) -> bool {
        let check = file.is_file();

        if check {
            self.discoveries.push(Discovery::File(file.str()));
        }

        check
    }

    pub fn discover_executable<S: AsRef<str>>(&mut self, exe: S) -> bool {
        let check = exe.is_exec();

        if check {
            self.discoveries.push(Discovery::Executable(exe.str()));
        }

        check
    }

    pub fn discover_folder<S: AsRef<str>>(&mut self, folder: S) -> bool {
        let check = folder.is_folder();

        if check {
            self.discoveries.push(Discovery::Folder(folder.str()));
        }

        check
    }

    pub fn discover_git_modules(&mut self) {
        if self.discover_file(STR_DOT_GITMODULES) {
            self.suggest(format!(
                "Found: '{}'. You may want to run: git submodule update --init --recursive",
                STR_DOT_GITMODULES
            ), );
        }
    }

    pub fn discover_target_folder(&mut self) {
        self.discover_folder(STR_TARGET);
    }

    pub fn discover_node_modules(&mut self) {
        self.discover_folder(STR_NODE_MODULES);
    }

    pub fn discover_std_stuff(&mut self) {
        self.discover_git_modules();
        self.discover_node_modules();
        self.discover_target_folder();
    }

    pub fn add_instruction(&mut self, step: Instruction) -> &mut Self {
        self.instructions.push(step);
        self
    }

    pub fn suggest<S: AsRef<str>>(&mut self, suggestion: S) -> &mut Self {
        self.add_instruction(Instruction::Suggest(suggestion.str()));
        self
    }

    pub fn find_build_instruction_from_exec<S: AsRef<str>>(
        &mut self,
        exec: S,
        args: Vec<Str>,
        builder_type: BuilderType,
        should_continue: ShouldContinue,
    ) -> Option<Instruction> {
        exec.which().map(|executable| Instruction::Build {
            builder_type,
            run_cmd: RunCmd::new(executable, args),
            should_continue,
            preconditions: vec![], // if we had not checked for the `exec`, then we shoudl have added a pre
        })
    }

    /// Adds a build instruction if the executable exists.
    pub fn add_builder_if_exec<S: AsRef<str>>(
        &mut self,
        exec: S,
        args: &[S],
        builder_type: BuilderType,
        should_continue: ShouldContinue,
    ) -> &mut Plan {
        if let Some(instr) = self.find_build_instruction_from_exec(
            exec,
            args.str_vec(),
            builder_type,
            should_continue,
        ) {
            self.add_instruction(instr);
        }

        self
    }

    /// Adds a build instruction if the file exists, regardless of whether the executable exists.
    /// See [CheckedThatExecutableExists::No].
    pub fn add_builder_if_file<S: AsRef<str>>(
        &mut self,
        file: S,
        exec: S,
        args: &[S],
        builder_type: BuilderType,
        should_continue: ShouldContinue,
    ) -> bool {
        if !file.is_file() {
            return false;
        }

        let instr = Instruction::Build {
            builder_type,
            run_cmd: RunCmd::new(exec.str(), args.str_vec()),
            should_continue,
            preconditions: vec![Condition::Executable(exec.str())],
        };

        self.add_instruction(instr);

        true
    }
}
