use crate::Str;

#[derive(Clone, Debug)]
pub enum BuilderType {
    BuildSh,
    MakeSh,
    Just,
    Make,
    Cargo,
    Sbt,
    Gradle,
    Dune,
    Bazel,
    Cmake,
    Other(Str),
}

/// Up to now, our concern has been "Build"
/// but since we are detecting things anyway
/// we should be able to do other actions as well.
#[allow(unused)]
#[derive(Clone, Debug)]
enum Action {
    Build,
    Test,
    Run,
}
