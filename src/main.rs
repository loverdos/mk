// SPDX-License-Identifier: MPL-2.0
#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

use mk::*;

fn main() {
    let mut plan = Plan::new();
    plan.discover_std_stuff();

    // TODO: args
    fn args<'a>() -> &'a [&'a str] {
        &[]
    }

    // custom build script
    // TODO: args
    plan.add_builder_if_exec(
        "./build.sh",
        args(),
        BuilderType::BuildSh,
        ShouldContinue::No,
    );

    // custom make script
    // TODO: args
    plan.add_builder_if_exec(
        "./make.sh",
        args(),
        BuilderType::MakeSh,
        ShouldContinue::No,
    );

    // just
    // TODO: args
    for justfile in ["Justfile", "justfile"] {
        if plan.add_builder_if_file(
            justfile,
            "just",
            args(),
            BuilderType::Just,
            ShouldContinue::No,
        ) {
            break;
        }
    }

    // The venerable make
    for makefile in ["Makefile", "makefile", "GNUmakefile"] {
        if plan.add_builder_if_file(
            makefile,
            "make",
            &["-f", makefile],
            BuilderType::Make,
            ShouldContinue::No,
        ) {
            break;
        }
    }

    // cargo
    plan.add_builder_if_file(
        "Cargo.toml",
        "cargo",
        &["build"],
        BuilderType::Cargo,
        ShouldContinue::No,
    );

    // sbt (Scala)
    plan.add_builder_if_file(
        "build.sbt",
        "sbt",
        &["compile"],
        BuilderType::Sbt,
        ShouldContinue::No,
    );

    // gradle
    plan.add_builder_if_file(
        "build.gradle",
        "gradle",
        &["build"],
        BuilderType::Gradle,
        ShouldContinue::No,
    );

    // dune (OCaml)
    plan.add_builder_if_file(
        "dune",
        "dune",
        &["build"],
        BuilderType::Dune,
        ShouldContinue::No,
    );

    // bazel
    plan.add_builder_if_file(
        "BUILD",
        "bazel",
        &["build", "--spawn_strategy=local", "//..."],
        BuilderType::Bazel,
        ShouldContinue::No,
    );

    if STR_CMAKELISTS_TXT.is_file() {
        let instruction = if STR_BUILD.is_folder() {
            Instruction::Suggest("Run this: cd build && cmake .. && make".str())
        } else {
            Instruction::Build {
                builder_type: BuilderType::Cmake,
                run_cmd: RunCmd::new("cmake".str(), vec![".".str()]),
                should_continue: ShouldContinue::No,
                preconditions: vec![],
            }
        };

        plan.add_instruction(instruction);

        // plan.add_instruction(Instruction::If(
        //     Condition::File("CMakeLists.txt".str()),
        //     Box::new(Instruction::If(
        //         Condition::Folder("build".str()),
        //         Box::new(Instruction::Suggest(
        //             "Run this: cd build && cmake .. && make".str(),
        //         )),
        //         Box::new(Instruction::Build {
        //             builder_type: BuilderType::Cmake,
        //             run_cmd: RunCmd::new("cmake".str(), vec![".".str()]),
        //             should_continue: ShouldContinue::No,
        //             preconditions: vec![],
        //         }),
        //     )),
        //     Box::new(Instruction::NoOp),
        // ));
    }

    if !plan.has_builders() {
        plan.suggest("Could not find any known build system.");
    }

    log!("Plan: {:#?}", plan);

    VM::new().execute_plan(&plan);
}
