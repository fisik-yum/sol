use std::collections::HashMap;
use std::iter::Peekable;

use crate::internal::tokenize::{Token, Tokenizer};
use crate::internal::warnings::Error;
pub enum Op<'src> {
    TAL(u64),
    NAD(unitsol::Matrai),
    FN(&'src str),
    BLOCK(unitsol::Matrai),
    INSPECT(&'src str),
    RESET,
    DELETE(&'src str),
}

impl<'src> Op<'src> {
    pub fn is_interactive(&self) -> bool {
        return matches!(self, Op::INSPECT(_) | Op::RESET | Op::DELETE(_));
    }
}

pub fn parse<'src>(
    tokenizer: Tokenizer<'src>,
    mem: &mut HashMap<&'src str, unitsol::Matrai>,
) -> Result<Vec<Op<'src>>, Error<'src>> {
    let mut tok_stream = tokenizer.peekable();
    let iter = tok_stream.by_ref();
    // builds the bytecode "tape"
    let mut tape: Vec<Op> = vec![];
    // gap tracking
    let mut in_gap = false;

    while let Some(span) = iter.peek() {
        match span.token() {
            Token::Tal => {
                tape.push(parse_tal(iter)?);
            }
            Token::Nad => {
                tape.push(parse_nad(iter)?);
            }
            Token::Seq => {
                let (lit, val) = parse_seq(iter)?;
                mem.insert(lit, val);
            }
            Token::Literal => {
                tape.push(parse_fcl(iter)?);
            }
            Token::Figure => {
                tape.push(parse_fig(iter)?);
            }
            Token::Inspect => {
                tape.push(parse_ins(iter)?);
            }
            Token::Reset => {
                tape.push(Op::RESET);
                iter.next();
            }
            Token::Control => {
                if span.text() == "(" && !in_gap {
                    in_gap = !in_gap;
                    iter.next();
                } else if span.text() == ")" && in_gap {
                    in_gap = !in_gap;
                    iter.next();
                } else {
                    return Err(Error::parser("non-gap control token encountered", *span));
                }
            }
            _ => {}
        }
    }
    Ok(tape)
}

fn parse_tal<'p>(iter: &mut Peekable<Tokenizer<'p>>) -> Result<Op<'p>, Error<'p>> {
    iter.next();
    if let Some(span) = iter.next_if(|x| x.is(Token::Figure)) {
        let val: u64 = span.text().parse().unwrap(); // TODO: remove unwrap
        return Ok(Op::TAL(val));
    }
    return Err(fallback_error(iter));
}
fn parse_nad<'p>(iter: &mut Peekable<Tokenizer<'p>>) -> Result<Op<'p>, Error<'p>> {
    iter.next();
    if let Some(span) = iter.next_if(|x| x.is(Token::Figure)) {
        let val: u64 = span.text().parse().unwrap(); // TODO: remove unwrap
        return Ok(Op::NAD(val));
    }
    return Err(fallback_error(iter));
}

fn parse_fig<'p>(iter: &mut Peekable<Tokenizer<'p>>) -> Result<Op<'p>, Error<'p>> {
    if let Some(span) = iter.next_if(|x| x.is(Token::Figure)) {
        let val: u64 = span.text().parse().unwrap();
        return Ok(Op::BLOCK(val));
    }
    return Err(fallback_error(iter));
}
fn parse_fcl<'p>(iter: &mut Peekable<Tokenizer<'p>>) -> Result<Op<'p>, Error<'p>> {
    if let Some(span) = iter.next_if(|x| x.is(Token::Literal)) {
        let val: &str = span.text();
        return Ok(Op::FN(val));
    }
    return Err(fallback_error(iter));
}
fn parse_ins<'p>(iter: &mut Peekable<Tokenizer<'p>>) -> Result<Op<'p>, Error<'p>> {
    iter.next();
    if let Some(span) = iter.next_if(|x| x.is(Token::Literal)) {
        let val: &str = span.text();
        return Ok(Op::INSPECT(val));
    }
    return Err(fallback_error(iter));
}
fn parse_seq<'p>(iter: &mut Peekable<Tokenizer<'p>>) -> Result<(&'p str, u64), Error<'p>> {
    iter.next();
    // TODO: reorg into less bp
    if let Some(mark) = iter.next_if(|x| x.is(Token::Literal)) {
        let mut seq: u64 = 0; //ASTNode::Sequence(mark.text(), vec![]);
        if let Some(_) = iter.next_if(|x| x.is(Token::Control) && x.text() == "{") {
            while let Some(span) = iter.peek() {
                if span.text() == "}" && span.is(Token::Control) {
                    iter.next();
                    return Ok((mark.text(), seq));
                } else if span.text() == "{" && span.is(Token::Control) {
                    return Err(Error::parser("orphan control character", *span));
                }
                match span.token() {
                    Token::Figure => {
                        let val: u64 = span.text().parse().unwrap();
                        seq += val;
                        // NOTE: do we need?
                        iter.next();
                    }
                    Token::Control => {
                        // filters to only gap () syntactic sugar, so we don't care
                        iter.next();
                    }
                    _ => {
                        return Err(Error::parser("token forbidden in sequence", *span));
                    }
                }
            }
        }
    }
    return Err(fallback_error(iter));
}
fn fallback_error<'p>(iter: &mut Peekable<Tokenizer<'p>>) -> Error<'p> {
    if let Some(err_token) = iter.next() {
        return Error::parser("unexpected error", err_token);
    }
    return Error::global("Parser: token stream ended abruptly.".to_string());
}
