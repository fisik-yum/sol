use crate::internal::{parser, warnings::Error};

pub trait Transform {
    fn mutate<'m>(&self, root: Vec<parser::Op<'m>>) -> Result<Vec<parser::Op<'m>>, Error<'m>>;
}

pub struct RemoveInteractive;

impl RemoveInteractive {
    pub fn new() -> Self {
        Self
    }
}
impl Transform for RemoveInteractive {
    fn mutate<'m>(&self, root: Vec<parser::Op<'m>>) -> Result<Vec<parser::Op<'m>>, Error<'m>> {
        let f = root.into_iter().filter(|op| !op.is_interactive());
        let ret: Vec<parser::Op> = f.collect();
        Ok(ret)
    }
}
