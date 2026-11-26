use crate::sys::{ast::ASTNode, warnings::Error};

pub fn seq_count_m<'p>(head: &ASTNode<'p>) -> Result<u64, Error<'p>> {
    let mut res: u64 = 0;

    match head {
        ASTNode::Sequence(_s, children) => {
            for child in children {
                match &child {
                    ASTNode::Figure(u) => res = res + u,
                    _ => {
                        return Err(Error::global(
                            "encountered illegal node in sequence".to_string(),
                        ));
                    }
                }
            }
            Ok(res)
        }
        _ => {
            return Err(Error::global(
                "cannot invoke helper on non-sequence node".to_string(),
            ));
        }
    }
}
