use crate::sys::{parser, warnings::Error};

pub trait Transform {
    fn mutate<'m>(&self, root: Vec<parser::Op>) -> Result<Vec<parser::Op>, Error<'m>>;
}

pub struct RemoveInteractive;

impl RemoveInteractive {
    pub fn new() -> Self {
        Self
    }
}
impl Transform for RemoveInteractive {
    fn mutate<'m>(&self, root: Vec<parser::Op>) -> Result<Vec<parser::Op>, Error<'m>> {
        let f = root.into_iter().filter(|op| !op.is_interactive());
        let ret: Vec<parser::Op> = f.collect();
        Ok(ret)
    }
}
