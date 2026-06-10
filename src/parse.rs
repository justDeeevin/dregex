use crate::{Flags, Pattern, Quant, Regex};
use chumsky::{
    IterParser, ParseResult, Parser,
    error::Rich,
    extra::Err,
    primitive::{any, choice, just, none_of, set},
    recursive::recursive,
    select,
    text::{digits, unicode::ident},
};
use either::Either;
use std::borrow::Cow;

pub fn parse<'a>(literal: &'a str) -> ParseResult<Regex<'a>, Rich<'a, char>> {
    let parser = parse_pattern()
        .delimited_by(just('/'), just('/'))
        .then(parse_flags())
        .map(|(pat, flags)| Regex {
            pat,
            flags,
            literal,
        });
    #[cfg(feature = "debug")]
    let _ = std::fs::write("parser.svg", parser.debug().to_railroad_svg().to_string());

    parser.parse(literal)
}

fn parse_pattern<'a>() -> impl Parser<'a, &'a str, Pattern<'a>, Err<Rich<'a, char>>> {
    recursive(|this| {
        choice((
            just('^').to(Pattern::Start).labelled("start"),
            just('$').to(Pattern::End).labelled("end"),
            parse_group(this),
            parse_set(),
            parse_class(),
            parse_literal().map(Pattern::Literal),
        ))
        .foldl(parse_quant().repeated(), |pat, quant| Pattern::Quant {
            pat: Box::new(pat),
            quant,
        })
        .repeated()
        .at_least(1)
        .collect()
        .map(flatten(Pattern::Concat))
        .separated_by(just('|'))
        .collect()
        .map(flatten(Pattern::Alt))
    })
    .labelled("pattern")
}

fn parse_literal<'a>() -> impl Parser<'a, &'a str, Cow<'a, str>, Err<Rich<'a, char>>> + Clone {
    const SPECIALS: &str = r#"()[{|*+?/\.^$"#;

    // TODO: unicode escape
    none_of(SPECIALS)
        .repeated()
        .at_least(1)
        .to_slice()
        .map(Either::Left)
        .or(just('\\')
            .ignore_then(int().map(|i: u8| i as char).or(any()))
            .map(Either::Right))
        .repeated()
        .at_least(1)
        .collect::<Vec<_>>()
        .map(|parts| {
            if let [Either::Left(s)] = parts.as_slice() {
                Cow::Borrowed(*s)
            } else {
                Cow::Owned(parts.into_iter().fold(String::new(), |mut acc, v| {
                    match v {
                        Either::Left(s) => acc += s,
                        Either::Right(c) => acc.push(c),
                    }
                    acc
                }))
            }
        })
        .labelled("text")
}

fn flatten<'a>(
    collection: fn(Vec<Pattern<'a>>) -> Pattern<'a>,
) -> impl Fn(Vec<Pattern<'a>>) -> Pattern<'a> + Clone {
    move |mut pats| {
        if pats.len() == 1 {
            pats.pop().unwrap()
        } else {
            collection(pats)
        }
    }
}

fn parse_quant<'a>() -> impl Parser<'a, &'a str, Quant, Err<Rich<'a, char>>> + Clone {
    select! {
        '?' => Either::Right((0, Some(1))),
        '*' =>Either::Right((0, None)),
        '+' =>Either::Right((1, None)),
    }
    .labelled("?, +, or *")
    .or(int()
        .then(just(',').then(int().or_not()).or_not())
        .delimited_by(just('{'), just('}'))
        .map(|(l, r)| {
            if let Some((_, r)) = r {
                Either::Right((l, r))
            } else {
                Either::Left(l)
            }
        }))
    .then(just('?').or_not().map(|o| o.is_some()))
    .map(|(n, lazy)| Quant { n, lazy })
    .labelled("quantifier")
}

fn int<'a, T: std::str::FromStr>() -> impl Parser<'a, &'a str, T, Err<Rich<'a, char>>> + Clone
where
    T::Err: std::fmt::Debug,
{
    digits(10)
        .to_slice()
        .from_str()
        .unwrapped()
        .labelled("integer")
}

fn parse_set<'a>() -> impl Parser<'a, &'a str, Pattern<'a>, Err<Rich<'a, char>>> + Clone {
    let char = just('\\').ignore_then(any()).or(none_of("]"));

    just('^')
        .or_not()
        .then(
            char.then(just('-').ignore_then(char).or_not())
                .map(|(start, end)| match end {
                    Some(end) => Either::Right(start..=end),
                    None => Either::Left(start),
                })
                .repeated()
                .collect()
                .map(Pattern::Set),
        )
        .delimited_by(just('['), just(']'))
        .map(|(neg, set)| {
            if neg.is_some() {
                Pattern::Not(Box::new(set))
            } else {
                set
            }
        })
        .labelled("set")
}

fn parse_group<'a>(
    pat: impl Parser<'a, &'a str, Pattern<'a>, Err<Rich<'a, char>>> + Clone,
) -> impl Parser<'a, &'a str, Pattern<'a>, Err<Rich<'a, char>>> + Clone {
    just('?')
        .ignore_then(
            just(':')
                .to(None)
                .or(ident().delimited_by(just('<'), just('>')).map(Some)),
        )
        .or_not()
        .map(|capture| {
            if capture == Some(None) {
                None
            } else if capture.is_none() {
                Some(None)
            } else {
                capture
            }
        })
        .then(pat.map(Box::new))
        .delimited_by(just('('), just(')'))
        .map(|(capture, pat)| Pattern::Group { capture, pat })
        .labelled("group")
}

fn parse_class<'a>() -> impl Parser<'a, &'a str, Pattern<'a>, Err<Rich<'a, char>>> + Clone {
    choice((
        just('.').to(Pattern::Dot),
        just("\\w").to(Pattern::Word),
        just("\\W").to(Pattern::Not(Box::new(Pattern::Word))),
        just("\\d").to(Pattern::Digit),
        just("\\D").to(Pattern::Not(Box::new(Pattern::Digit))),
        just("\\s").to(Pattern::Space),
        just("\\S").to(Pattern::Not(Box::new(Pattern::Space))),
        just("\\b").to(Pattern::Boundary),
        just("\\B").to(Pattern::Not(Box::new(Pattern::Boundary))),
    ))
    .labelled("class")
}

fn parse_flags<'a>() -> impl Parser<'a, &'a str, Flags, Err<Rich<'a, char>>> {
    set((
        just('i').or_not(),
        just('g').or_not(),
        just('m').or_not(),
        just('u').or_not(),
        just('s').or_not(),
    ))
    .map(|(i, g, m, u, s)| {
        let mut flags = Flags::empty();
        if i.is_some() {
            flags |= Flags::IGNORE_CASE
        }
        if g.is_some() {
            flags |= Flags::GLOBAL
        }
        if m.is_some() {
            flags |= Flags::MULTILINE
        }
        if u.is_some() {
            flags |= Flags::UNICODE
        }
        if s.is_some() {
            flags |= Flags::DOTALL
        }
        flags
    })
}
