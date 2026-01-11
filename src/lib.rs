macro_rules! make_yes_no_enum {
    ($name:ident) => {
        #[allow(dead_code)]
        #[derive(Clone, Debug)]
        pub enum $name {
            Yes,
            No,
        }
        impl $name {
            pub fn yes(&self) -> bool {
                matches!(self, $name::Yes)
            }

            pub fn no(&self) -> bool {
                matches!(self, $name::No)
            }
        }
    };
}

make_yes_no_enum!(ShouldExit);
make_yes_no_enum!(ShouldContinue);

#[macro_export]
macro_rules! LOG_PREFIX {
    () => {{
        use console::style;
        format_args!(
            "{}{}{}",
            style("=").green(),
            style("mk").green().bold(),
            style("=").green()
        )
    }};
}

#[macro_export]
macro_rules! log {
    () => {
        eprintln!();
    };
    ($($arg:tt)*) => {{
        use std::fmt::Write as _;

        let prefix = $crate::LOG_PREFIX!();
        let mut buf = String::new();
        let _ = write!(&mut buf, $($arg)*);
        for line in buf.lines() {
            eprintln!("{} {}", prefix, line);
        }

        // // `format_args!` avoids allocation; `Arguments` implements `Display`.
        // eprintln!("{} {}", LOG_PREFIX!(), format_args!($($arg)*));
    }};

}

mod builder;
mod consts;
mod instruction;
mod plan;
mod vm;

pub use builder::*;
pub use consts::*;
pub use instruction::*;
pub use plan::*;
pub use shellme::*;
pub use vm::*;
