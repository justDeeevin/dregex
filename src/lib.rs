pub mod parse;

use either::Either;
use std::{borrow::Cow, ops::RangeInclusive};

// TODO: lookaround?

#[derive(Debug)]
pub struct Regex<'a> {
    pub flags: Flags,
    pub pat: Pattern<'a>,
    pub literal: &'a str,
}

bitflags::bitflags! {
    #[derive(Debug)]
    pub struct Flags: u8 {
        const IGNORE_CASE = 1 << 0;
        const GLOBAL = 1 << 1;
        const MULTILINE = 1 << 2;
        const UNICODE = 1 << 3;
        const DOTALL = 1 << 4;
    }
}

#[derive(Clone, Debug)]
pub enum Pattern<'a> {
    Concat(Vec<Self>),
    Literal(Cow<'a, str>),
    Not(Box<Self>),
    Set(Vec<Either<char, RangeInclusive<char>>>),
    Dot,
    Word,
    Digit,
    Space,
    // TODO: Unicode
    Start,
    End,
    Boundary,
    Group {
        capture: Option<Option<&'a str>>,
        pat: Box<Self>,
    },
    Quant {
        quant: Quant,
        pat: Box<Self>,
    },
    Alt(Vec<Self>),
}

#[derive(Clone, Debug)]
pub struct Quant {
    pub n: Either<usize, (usize, Option<usize>)>,
    pub lazy: bool,
}

pub trait Machine: Sized {
    fn step(self, c: Option<char>) -> Result<Self, bool>;
}
