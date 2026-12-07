#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Hours {
    #[default]
    TwentyFour,
    Twelve {
        am: String,
        pm: String,
        mark_first: bool,
    },
}

const TWELVE: [char; 2] = ['h', 'K'];
const TWENTY_FOUR: [char; 2] = ['H', 'k'];
const MARKS: [char; 4] = ['t', 'a', 'b', 'B'];

impl Hours {
    pub fn of_picture(picture: &str, am: &str, pm: &str) -> Self {
        let mut quoted = false;
        let mut hour = None;
        let mut mark = None;
        for (at, letter) in picture.chars().enumerate() {
            if letter == '\'' {
                quoted = !quoted;
                continue;
            }
            if quoted {
                continue;
            }
            if hour.is_none() && (TWELVE.contains(&letter) || TWENTY_FOUR.contains(&letter)) {
                hour = Some((at, TWELVE.contains(&letter)));
            }
            if mark.is_none() && MARKS.contains(&letter) {
                mark = Some(at);
            }
        }
        match hour {
            Some((hour_at, true)) => Self::Twelve {
                am: said_or(am, "AM"),
                pm: said_or(pm, "PM"),
                mark_first: mark.is_some_and(|mark_at| mark_at < hour_at),
            },
            _ => Self::TwentyFour,
        }
    }
}

fn said_or(said: &str, fallback: &str) -> String {
    let said = said.trim();
    if said.is_empty() {
        fallback.to_owned()
    } else {
        said.to_owned()
    }
}

#[cfg(test)]
#[path = "hours_test.rs"]
mod tests;
