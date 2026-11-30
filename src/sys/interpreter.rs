use crate::sys::parser::{self, Op};
use crate::sys::tokenize;
use crate::sys::transforms::Transform;
use crate::sys::warnings::Error;
use std::collections::HashMap;
use std::fmt::Display;
use std::io::Write;
use unitsol;

pub struct Interpreter<'src> {
    memory: HashMap<&'src str, unitsol::Matrai>,
    pipeline: Vec<Box<dyn Transform>>,
    pub running_count: ExecutionResult,
    pub nadai: unitsol::Matrai,
    pub talam: Option<u64>,
    stdout: std::io::Stdout,
}
impl<'src> Interpreter<'src> {
    pub fn new() -> Self {
        Self {
            memory: HashMap::new(),
            pipeline: vec![],
            running_count: ExecutionResult::new(0, unitsol::Aksara::zero()),
            nadai: 4u64,
            talam: None,
            stdout: std::io::stdout(),
        }
    }
    pub fn add_transform(&mut self, stage: Box<dyn Transform>) {
        self.pipeline.push(stage);
    }

    fn ingest(&self, mut input: Vec<Op>) -> Vec<Op> {
        for stage in self.pipeline.as_slice() {
            input = stage.mutate(input).unwrap();
        }
        input
    }
    pub fn add_memory(&mut self, k: &'src str, v: unitsol::Matrai) {
        self.memory.insert(k, v);
    }
    pub fn execute_str(&mut self, s: &'src str) -> Result<ExecutionResult, Error<'src>> {
        let tokens = tokenize::Tokenizer::from(s);
        let mut ops = parser::parse(tokens, &mut self.memory)?;
        ops = self.ingest(ops);
        return self.execute_tape(ops);
    }
    pub fn execute_tape(&mut self, ops: Vec<Op>) -> Result<ExecutionResult, Error<'src>> {
        let mut tape = ops.iter();
        let mut aks = unitsol::Aksara::zero();
        let mut mat: unitsol::Matrai = 0;
        while let Some(op) = tape.next() {
            match op {
                Op::TAL(u) => {
                    if self.talam.is_some() {
                        return Err(Error::environment("cannot redefine tal".to_string()));
                    }
                    self.talam = Some(*u)
                }
                Op::NAD(u) => {
                    self.nadai = *u;
                }
                Op::BLOCK(u) => {
                    self.chk_tal_def()?;
                    mat = mat + *u;
                    aks = aks + unitsol::Aksara::from_matrai(*u, self.nadai)
                }
                Op::FN(s) => {
                    self.chk_tal_def()?;
                    if let Some(u) = self.memory.get(s.as_str()) {
                        mat = mat + *u;
                        aks = aks + unitsol::Aksara::from_matrai(*u, self.nadai)
                    } else {
                        return Err(Error::environment(format!("undefined seq: {}", s)));
                    }
                }
                Op::INSPECT(s) => {
                    if let Some(u) = self.memory.get(s.as_str()) {
                        let _ = write!(self.stdout, "inspect {s}: {u}");
                    } else {
                        return Err(Error::environment(format!("undefined seq: {}", s)));
                    }
                }
                Op::RESET => {
                    self.running_count = ExecutionResult::default();
                    let _ = write!(self.stdout, "reset running count");
                }
                Op::DELETE(s) => {
                    if let Some(_) = self.memory.remove_entry(s.as_str()) {
                        let _ = write!(self.stdout, "removed symbol: {}", s);
                    } else {
                        return Err(Error::GlobalError(format!(
                            "failed to remove symbol: {}",
                            s
                        )));
                    }
                }
            }
        }
        // write out result
        let res = ExecutionResult::new(mat, aks);
        let _ = writeln!(self.stdout, "current: {}", res);
        self.running_count.add(res);
        let _ = writeln!(self.stdout, "global: {}", self.running_count);
        let _ = writeln!(self.stdout, "ava: {}", self.running_ava());
        return Ok(res);
    }
    fn chk_tal_def(&self) -> Result<(), Error<'src>> {
        if self.talam.is_none() {
            return Err(Error::EnvironmentError("undefined tal".to_string()));
        }
        Ok(())
    }

    pub fn running_ava(&self) -> unitsol::Avartana {
        return self.running_count.aks / unitsol::Talam::new(self.talam.unwrap());
    }
}
#[derive(Clone, Copy)]
pub struct ExecutionResult {
    mat: unitsol::Matrai,
    aks: unitsol::Aksara,
}
impl ExecutionResult {
    pub fn new(mat: unitsol::Matrai, aks: unitsol::Aksara) -> Self {
        Self { mat, aks }
    }
    pub fn add(&mut self, rhs: Self) {
        self.mat = self.mat + rhs.mat;
        self.aks = self.aks.clone() + rhs.aks;
    }
}
impl Default for ExecutionResult {
    fn default() -> Self {
        Self {
            mat: 0,
            aks: unitsol::Aksara::zero(),
        }
    }
}

impl Display for ExecutionResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} | {}",
            unitsol::util::format_matrai(self.mat),
            self.aks
        )
    }
}
