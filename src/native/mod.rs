//! Native-code intelligence: iced-x86 disassembly, function catalog,
//! control-flow graphs, string and cross-reference analysis.
//!
//! Contract: read-only static analysis of the PE selected by the global
//! `--input`. Produces the function catalog consumed by `signatures`,
//! `symbols`, and `migration`. `classes`/`class`/`methods`/`method`/
//! `strings` are query views over the catalog artifacts; `functions`
//! builds the catalog; `xrefs` emits the cross-reference graph.
//!
//! Status: skeleton — implemented by the native-analysis wave.

use crate::error::BhError;

/// CLI arguments for `classes`.
#[derive(Debug, Clone, clap::Args)]
pub struct ClassesArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `class <name>`.
#[derive(Debug, Clone, clap::Args)]
pub struct ClassArgs {
    /// Class name (runtime QName or plain name) to inspect.
    #[arg(value_name = "NAME")]
    pub name: String,
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `methods`.
#[derive(Debug, Clone, clap::Args)]
pub struct MethodsArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `method <name>`.
#[derive(Debug, Clone, clap::Args)]
pub struct MethodArgs {
    /// Method name (optionally `Class::method`) to inspect.
    #[arg(value_name = "NAME")]
    pub name: String,
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `functions`.
#[derive(Debug, Clone, clap::Args)]
pub struct FunctionsArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `strings`.
#[derive(Debug, Clone, clap::Args)]
pub struct StringsArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// CLI arguments for `xrefs`.
#[derive(Debug, Clone, clap::Args)]
pub struct XrefsArgs {
    #[command(flatten)]
    pub globals: crate::cli::GlobalArgs,
}

/// Entry point for the `classes` subcommand.
pub fn run_classes(args: &ClassesArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("native::run_classes"))
}

/// Entry point for the `class <name>` subcommand.
pub fn run_class(args: &ClassArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("native::run_class"))
}

/// Entry point for the `methods` subcommand.
pub fn run_methods(args: &MethodsArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("native::run_methods"))
}

/// Entry point for the `method <name>` subcommand.
pub fn run_method(args: &MethodArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("native::run_method"))
}

/// Entry point for the `functions` subcommand.
pub fn run_functions(args: &FunctionsArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("native::run_functions"))
}

/// Entry point for the `strings` subcommand.
pub fn run_strings(args: &StringsArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("native::run_strings"))
}

/// Entry point for the `xrefs` subcommand.
pub fn run_xrefs(args: &XrefsArgs) -> Result<(), BhError> {
    let _ = args;
    Err(BhError::NotImplemented("native::run_xrefs"))
}
