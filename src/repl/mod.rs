use rustyline::error::ReadlineError;
use rustyline::history::MemHistory;
use rustyline::{Config, Editor};
use sol::Interpreter;
use sol::sys::warnings::Error;

pub struct REPL<'e> {
    editor: rustyline::Editor<(), MemHistory>,
    environment: Interpreter<'e>,
}

impl<'e> REPL<'e> {
    pub fn new() -> Self {
        let conf = Config::builder();
        let editor = Editor::with_history(conf.build(), MemHistory::new()).unwrap();
        Self {
            editor,
            environment: Interpreter::new(),
        }
    }

    pub fn run(&mut self) -> Result<(), Error<'e>> {
        loop {
            let readline = self.editor.readline("#>>>  ");
            match readline {
                Ok(read) => {
                    let _ = self.editor.add_history_entry(read.as_str());
                    let leaked_str: &'static str = Box::leak(read.into_boxed_str());
                    let (res, fields) = self.environment.execute_str(leaked_str)?;
                    for f in fields {
                        println!("{}", f)
                    }
                    println!("current: {}", &res);
                    self.environment.running_count.add(res);
                    println!("global: {}", self.environment.running_count);
                    println!("ava: {}", self.environment.running_ava());
                }
                Err(ReadlineError::Interrupted) => {
                    println!("CTRL-C");
                    break;
                }
                Err(ReadlineError::Eof) => {
                    println!("CTRL-D");
                    break;
                }
                Err(err) => {
                    println!("Error: {:?}", err);
                    break;
                }
            }
        }
        Ok(())
    }
}
