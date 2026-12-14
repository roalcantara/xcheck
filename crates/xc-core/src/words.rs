//! Pure word lexer shared by `next`, `add`, and `update`.

use crate::named_date::NamedDate;

/// A task field addressable by `key:value` or `no:<field>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Project,
    Due,
    Wait,
    Depends,
    Priority,
    Urgency,
    Tags,
}

impl Field {
    /// Returns the lowercase key name for this field.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::Due => "due",
            Self::Wait => "wait",
            Self::Depends => "depends",
            Self::Priority => "priority",
            Self::Urgency => "urgency",
            Self::Tags => "tags",
        }
    }

    /// Parses a lowercase field key.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "project" => Some(Self::Project),
            "due" => Some(Self::Due),
            "wait" => Some(Self::Wait),
            "depends" => Some(Self::Depends),
            "priority" => Some(Self::Priority),
            "urgency" => Some(Self::Urgency),
            "tags" => Some(Self::Tags),
            _ => None,
        }
    }
}

/// A single CLI argument classified by the shared word grammar.
#[derive(Debug, Clone, PartialEq)]
pub enum Word {
    Text(String),
    Tag(String),
    Untag(String),
    UntagAll,
    Date(NamedDate),
    NotDate(NamedDate),
    Project(String),
    NotProject(String),
    Unproject,
    Urgency(f64),
    Depend(String),
    Undepend(String),
    UndependAll,
    Set { field: Field, value: String },
    Missing(Field),
    Sort(String),
    Meta { key: String, value: String },
    NearMiss(String),
}

impl Word {
    /// Whether `next` narrows its list by this word; `next` is implied by such words.
    #[must_use]
    pub const fn is_filter(&self) -> bool {
        matches!(
            self,
            Self::Project(_)
                | Self::NotProject(_)
                | Self::Tag(_)
                | Self::Untag(_)
                | Self::Date(_)
                | Self::NotDate(_)
                | Self::Missing(_)
                | Self::Sort(_)
                | Self::Set { .. }
                | Self::Meta { .. }
        )
    }
}

/// Classifies one CLI argument into a typed [`Word`].
#[must_use]
pub fn lex(arg: &str) -> Word {
    if arg.chars().any(char::is_whitespace) {
        return Word::Text(arg.to_string());
    }

    if let Some(word) = lex_sigil(arg) {
        return word;
    }

    if let Some((key, value)) = arg.split_once(':') {
        return lex_key_value(key, value);
    }

    Word::Text(arg.to_string())
}

fn lex_sigil(arg: &str) -> Option<Word> {
    if let Some(rest) = arg.strip_prefix("-+") {
        return Some(if rest.is_empty() {
            Word::UntagAll
        } else if let Some(date) = NamedDate::parse_upper(rest) {
            Word::NotDate(date)
        } else if is_valid_tag(rest) {
            Word::Untag(rest.to_string())
        } else {
            Word::NearMiss(arg.to_string())
        });
    }

    if let Some(rest) = arg.strip_prefix("-@") {
        return Some(if rest.is_empty() {
            Word::Unproject
        } else if is_valid_project(rest) {
            Word::NotProject(rest.to_string())
        } else {
            Word::NearMiss(arg.to_string())
        });
    }

    if let Some(rest) = arg.strip_prefix("-:") {
        return Some(if rest.is_empty() {
            Word::UndependAll
        } else if is_valid_id(rest) {
            Word::Undepend(rest.to_string())
        } else {
            Word::NearMiss(arg.to_string())
        });
    }

    if let Some(rest) = arg.strip_prefix('+') {
        return Some(if let Some(date) = NamedDate::parse_upper(rest) {
            Word::Date(date)
        } else if is_valid_tag(rest) {
            Word::Tag(rest.to_string())
        } else {
            Word::NearMiss(arg.to_string())
        });
    }

    if let Some(rest) = arg.strip_prefix('@') {
        return Some(if is_valid_project(rest) {
            Word::Project(rest.to_string())
        } else {
            Word::NearMiss(arg.to_string())
        });
    }

    if let Some(rest) = arg.strip_prefix('%') {
        return Some(if is_valid_number(rest) {
            rest.parse::<f64>()
                .map_or_else(|_| Word::NearMiss(arg.to_string()), Word::Urgency)
        } else {
            Word::NearMiss(arg.to_string())
        });
    }

    if let Some(rest) = arg.strip_prefix(':') {
        return Some(if is_valid_id(rest) {
            Word::Depend(rest.to_string())
        } else {
            Word::NearMiss(arg.to_string())
        });
    }

    None
}

fn lex_key_value(key: &str, value: &str) -> Word {
    if key == "no"
        && let Some(field) = Field::parse(value)
    {
        return Word::Missing(field);
    }

    if key == "sort" {
        return Word::Sort(value.to_string());
    }

    if let Some(field) = Field::parse(key)
        && field != Field::Tags
    {
        return Word::Set {
            field,
            value: value.to_string(),
        };
    }

    Word::Meta {
        key: key.to_string(),
        value: value.to_string(),
    }
}

fn is_valid_tag(s: &str) -> bool {
    let mut bytes = s.bytes();
    let Some(first) = bytes.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return false;
    }
    bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
}

pub(crate) fn is_valid_project(s: &str) -> bool {
    !s.is_empty()
        && s.split('.')
            .all(|seg| !seg.is_empty() && seg.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))
}

fn is_valid_number(s: &str) -> bool {
    if let Some((int_part, frac_part)) = s.split_once('.') {
        !int_part.is_empty()
            && !frac_part.is_empty()
            && int_part.bytes().all(|b| b.is_ascii_digit())
            && frac_part.bytes().all(|b| b.is_ascii_digit())
    } else {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
    }
}

pub(crate) fn is_valid_id(s: &str) -> bool {
    s.len() == 4 && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

pub(crate) fn parse_word_priority(value: &str) -> Option<crate::model::Priority> {
    match value {
        "high" | "H" => Some(crate::model::Priority::High),
        "medium" | "M" => Some(crate::model::Priority::Medium),
        "low" | "L" => Some(crate::model::Priority::Low),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lexes_every_form() {
        assert_eq!(lex("+bug"), Word::Tag("bug".into()));
        assert_eq!(lex("+a_b.c-d"), Word::Tag("a_b.c-d".into()));
        assert_eq!(lex("+EOM"), Word::Date(NamedDate::Eom));
        assert_eq!(lex("+eom"), Word::Tag("eom".into()));
        assert_eq!(lex("-+bug"), Word::Untag("bug".into()));
        assert_eq!(lex("-+TODAY"), Word::NotDate(NamedDate::Today));
        assert_eq!(lex("-+"), Word::UntagAll);
        assert_eq!(lex("@acme.web"), Word::Project("acme.web".into()));
        assert_eq!(lex("-@acme"), Word::NotProject("acme".into()));
        assert_eq!(lex("-@"), Word::Unproject);
        assert_eq!(lex("%16"), Word::Urgency(16.0));
        assert_eq!(lex("%18.9"), Word::Urgency(18.9));
        assert_eq!(lex(":gLIS"), Word::Depend("gLIS".into()));
        assert_eq!(lex("-:gLIS"), Word::Undepend("gLIS".into()));
        assert_eq!(lex("-:"), Word::UndependAll);
        assert_eq!(
            lex("due:eom"),
            Word::Set {
                field: Field::Due,
                value: "eom".into()
            }
        );
        assert_eq!(
            lex("due:"),
            Word::Set {
                field: Field::Due,
                value: String::new()
            }
        );
        assert_eq!(
            lex("depends:-gLIS"),
            Word::Set {
                field: Field::Depends,
                value: "-gLIS".into()
            }
        );
        assert_eq!(lex("no:wait"), Word::Missing(Field::Wait));
        assert_eq!(lex("no:tags"), Word::Missing(Field::Tags));
        assert_eq!(lex("sort:due+,urgency-"), Word::Sort("due+,urgency-".into()));
        assert_eq!(
            lex("effort:S"),
            Word::Meta {
                key: "effort".into(),
                value: "S".into()
            }
        );
        assert_eq!(
            lex("https://x.y/z"),
            Word::Meta {
                key: "https".into(),
                value: "//x.y/z".into()
            }
        );
        assert_eq!(
            lex("tags:x"),
            Word::Meta {
                key: "tags".into(),
                value: "x".into()
            }
        );
    }

    #[test]
    fn is_filter_accepts_only_what_next_narrows_by() {
        for word in [
            "@web", "-@web", "+cli", "-+cli", "+EOM", "-+EOM", "no:due", "sort:due", "due:eom", "lead:x",
        ] {
            assert!(lex(word).is_filter(), "{word}");
        }
        for word in [
            "nxt",
            "fix login",
            "",
            "@",
            "-@",
            "-+",
            ":GWY9",
            "-:GWY9",
            "-:",
            "%16",
            "%abc",
        ] {
            assert!(!lex(word).is_filter(), "{word}");
        }
    }

    #[test]
    fn keeps_text_and_flags_near_misses() {
        for text in ["C++", "e-mail", "plain", "Fix login +bug", "a\tb"] {
            assert_eq!(lex(text), Word::Text(text.into()), "expected Text for {text:?}");
        }

        assert_eq!(
            lex("3:1"),
            Word::Meta {
                key: "3".into(),
                value: "1".into()
            }
        );

        for miss in [
            "+1", "+C++", "@", "@a..b", "@a/b", "%abc", "%", ":x", ":)", ":gLISx", "-+1", "-:xy",
        ] {
            assert_eq!(lex(miss), Word::NearMiss(miss.into()), "expected NearMiss for {miss:?}");
        }

        assert_eq!(
            lex("no:foo"),
            Word::Meta {
                key: "no".into(),
                value: "foo".into()
            }
        );
    }
}
