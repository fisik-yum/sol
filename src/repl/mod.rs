use reedline::{DefaultPrompt, Reedline, Signal};
use sol::Interpreter;
use sol::sys::warnings::Error;

pub struct REPL<'e> {
    engine: Reedline,
    interpreter: Interpreter<'e>,
}

impl<'e> REPL<'e> {
    pub fn new(interpreter: Interpreter<'e>) -> Self {
        Self {
            engine: Reedline::create(),
            interpreter,
        }
    }

    pub fn run(&mut self) -> Result<(), Error<'e>> {
        let prompt = DefaultPrompt::default();
        loop {
            let sig = self.engine.read_line(&prompt);
            match sig {
                Ok(Signal::Success(read)) => {
                    let leaked_str: &'static str = Box::leak(read.into_boxed_str());
                    if let Err(e) = self.interpreter.execute_str(leaked_str) {
                        eprintln!("{:?}", e);
                    }
                }
                Ok(Signal::CtrlC(_)) => {
                    println!("CTRL-C");
                    break;
                }
                Ok(Signal::CtrlD) => {
                    println!("CTRL-D");
                    break;
                }
                err => {
                    println!("Error: {:?}", err);
                    break;
                }
            }
        }
        Ok(())
    }
}
