/// `/^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$/`
#[derive(Default, PartialEq, Eq)]
enum State {
    #[default]
    Start,
    Au,
    Bc,
    Cu,
    Dc,
    Eu(usize),
    End,
}

impl State {
    const fn matches_a(c: char) -> bool {
        matches!(c, 'a'..='z' | 'A'..='Z' | '0'..='9' | '.' | '_' | '%' | '+' | '-')
    }

    const fn matches_b(c: char) -> bool {
        c == '@'
    }

    const fn matches_c(c: char) -> bool {
        matches!(c, 'a'..='z' | 'A'..='Z' | '0'..='9' | '.' | '-')
    }

    const fn matches_d(c: char) -> bool {
        c == '.'
    }

    const fn matches_e(c: char) -> bool {
        matches!(c, 'a'..='z' | 'A'..='Z' | '0'..='9')
    }
}

impl dregex::Machine for State {
    fn step(self, c: Option<char>) -> Result<Self, bool> {
        let Some(c) = c else {
            return Err(self == State::End);
        };
        match self {
            Self::Start => {
                if Self::matches_a(c) {
                    Ok(Self::Au)
                } else {
                    Err(false)
                }
            }
            Self::Au => {
                if Self::matches_a(c) {
                    Ok(self)
                } else if Self::matches_b(c) {
                    Ok(Self::Bc)
                } else {
                    Err(false)
                }
            }
            Self::Bc => {
                if Self::matches_c(c) {
                    Ok(Self::Cu)
                } else {
                    Err(false)
                }
            }
            Self::Cu => {
                if Self::matches_c(c) {
                    Ok(self)
                } else if Self::matches_d(c) {
                    Ok(Self::Dc)
                } else {
                    Err(false)
                }
            }
            Self::Dc => {
                if Self::matches_e(c) {
                    Ok(Self::Eu(0))
                } else {
                    Err(false)
                }
            }
            Self::Eu(n) => {
                if Self::matches_e(c) {
                    Ok(Self::Eu(n + 1))
                } else if n >= 2 {
                    Ok(Self::End)
                } else {
                    Err(false)
                }
            }
            Self::End => Err(false),
        }
    }
}

fn main() {}
