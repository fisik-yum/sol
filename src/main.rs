use anyhow::{Context, Ok, Result};
use clap::Parser;
use sol::sys::interpreter::Pipeline;
use sol::sys::{self, transforms};
mod repl;
use std::time;
use std::{fs, path::Path};
#[derive(Parser, Debug)]
#[command(version, about="Interpreter for Carnatic Percussion sequences", long_about = None)]
struct Args {
    #[arg(short = 'f', default_value_t="".to_string(),long = "file")]
    f: String,

    // open repl
    #[arg(
        short = 'r',
        long = "repl",
        default_value_t = false,
        help = "interactive mode"
    )]
    repl: bool,
    // print tree
    /*
    #[arg(
        short = 't',
        long = "tree",
        default_value_t = false,
        help = "print parse tree (debug)"
    )]
    tree: bool,
    */
}
fn main() -> Result<()> {
    let args = Args::parse();
    // no args

    // args handling
    if args.repl {
        let mut rep = repl::REPL::new();
        if let Err(e) = rep.run() {
            eprintln!("{:?}", e);
        }
        return Ok(());
    }
    let p = Path::new(args.f.as_str());
    let start = time::Instant::now();

    let f = fs::read(p).context("failed to read file")?;
    let t = String::from_utf8(f).context("failed to read file")?;

    let tokens = sys::tokenize::Tokenizer::from(t.as_str());

    let tree = match sys::parser::parse(tokens.clone()) {
        std::result::Result::Ok(tree) => tree,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    };

    let mut pipe = Pipeline::new();
    pipe.add_stage(&transforms::RemoveInteractive);
    let mut env = sys::interpreter::Environment::new();

    // ARG HANDLING CODE
    /*
    if args.tree {
        let _ = tree.prettyprint();
    }
    */

    //let (code, mem) = pipe.to_bytecode(tree).unwrap();
    let (code,mem) = tree;
    env.ingest_memory(mem);
    let (res, fields) = env.execute(code).unwrap();
    for f in fields {
        println!("{}", f);
    }
    println!("{}", res);
    let duration = (time::Instant::now() - start).as_micros();
    println!("finished executing {} in {} microseconds", args.f, duration);

    return Ok(());
}
