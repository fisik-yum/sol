use anyhow::{Context, Ok, Result};
use clap::Parser;
use sol::internal::transforms;
mod repl;
use std::time;
use std::{fs, path::Path};
#[derive(Parser, Debug)]
#[command(version, about="Interpreter for Carnatic Percussion sequences", long_about = None)]
struct Args {
    #[arg(short = 'f', long = "file")]
    f: Option<String>,

    // open repl
    #[arg(
        short = 'r',
        long = "repl",
        default_value_t = false,
        help = "interactive mode"
    )]
    repl: bool,
}
fn main() -> Result<()> {
    let args = Args::parse();
    // args handling
    match (args.f, args.repl) {
        (Some(file_name), true) => {
            let mut env = sol::Interpreter::new();
            let p = Path::new(file_name.as_str());
            let file_content = fs::read(p).context("failed to read file")?;
            match env.execute_str(
                str::from_utf8(file_content.as_slice()).context("failed to read file contents")?,
            ) {
                std::result::Result::Ok(res) => {
                    println!("{}", res)
                }
                Err(e) => {
                    eprintln!("{}", e);
                    std::process::exit(1);
                }
            }
            let mut rep = repl::REPL::new(env);
            if let Err(e) = rep.run() {
                eprintln!("{:?}", e);
            }
            return Ok(());
        }
        (Some(file_name), false) => {
            let start = time::Instant::now();
            let mut env = sol::Interpreter::new();
            env.add_transform(Box::new(transforms::RemoveInteractive));
            let p = Path::new(file_name.as_str());
            let file_content = fs::read(p).context("failed to read file")?;

            let res = match env.execute_str(
                str::from_utf8(file_content.as_slice()).context("failed to read file contents")?,
            ) {
                std::result::Result::Ok(tree) => tree,
                Err(e) => {
                    eprintln!("{}", e);
                    std::process::exit(1);
                }
            };
            println!("{} | {}", res, env.running_ava());
            let duration = (time::Instant::now() - start).as_micros();
            println!(
                "finished executing {} in {} microseconds",
                file_name, duration
            );
            return Ok(());
        }
        (None, true) => {
            let env = sol::Interpreter::new();
            let mut rep = repl::REPL::new(env);
            if let Err(e) = rep.run() {
                eprintln!("{:?}", e);
            }
            return Ok(());
        }
        _ => {
            return Ok(());
        }
    }
}
