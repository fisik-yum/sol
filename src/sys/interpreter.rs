use crate::sys::ast::ASTNode;
use crate::sys::warnings::Error;
use crate::sys::{parser::Op, transforms};
use std::collections::HashMap;
use std::fmt::Display;
use unitsol;

pub struct Pipeline<'p> {
    transform_path: Vec<&'p dyn transforms::Transform>,
}

impl<'p> Pipeline<'p> {
    pub fn new() -> Self {
        Self {
            transform_path: vec![],
        }
    }

    pub fn add_stage(&mut self, stage: &'p dyn transforms::Transform) {
        self.transform_path.push(stage);
    }

    pub fn ingest(&self, mut input: ASTNode<'p>) -> Result<ASTNode<'p>, Error<'p>> {
        for stage in self.transform_path.as_slice() {
            input = stage.mutate(input).unwrap();
        }
        Ok(input)
    }
}

pub struct Environment<'src> {
    memory: HashMap<&'src str, unitsol::Matrai>,
    pub running_count: ExecutionResult,
    pub nadai: unitsol::Matrai,
    talam: Option<u64>,
}
impl<'src> Environment<'src> {
    pub fn new() -> Self {
        Self {
            memory: HashMap::new(),
            running_count: ExecutionResult::new(0, unitsol::Aksara::zero()),
            nadai: 4u64,
            talam: None,
        }
    }
    pub fn ingest_memory(&mut self, mem: HashMap<&'src str, unitsol::Matrai>) {
        self.memory.extend(mem);
    }
    pub fn execute(&mut self, ops: Vec<Op>) -> Result<(ExecutionResult, Vec<String>), Error<'src>> {
        let mut tape = ops.iter();
        let mut aks = unitsol::Aksara::zero();
        let mut mat: unitsol::Matrai = 0;
        let mut fields: Vec<String> = vec![];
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
                        fields.push(format!("inspect {s}: {u}"));
                    } else {
                        return Err(Error::environment(format!("undefined seq: {}", s)));
                    }
                }
                Op::RESET => {
                    self.running_count = ExecutionResult::default();
                    fields.push("reset running count".to_string());
                }
            }
        }
        return Ok((ExecutionResult::new(mat, aks), fields));
    }
    fn chk_tal_def(&self) -> Result<(), Error<'src>> {
        if self.talam.is_none() {
            return Err(Error::EnvironmentError("undefined tal".to_string()));
        }
        Ok(())
    }
}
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
