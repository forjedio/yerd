//! Pure reading and editing of `.env` text.
//!
//! Reading and writing agree on which line counts: a key is set by an active
//! (not commented out) line in any of the forms `KEY=value`, `KEY = value` or
//! `export KEY=value`, and when a key appears more than once the last line
//! wins, which is the one Laravel uses.

use std::borrow::Cow;

/// The value of `key` in `env` (the text of a `.env` file), without its quotes
/// or trailing comment and with the escapes of a double-quoted value decoded.
/// `None` when no active line sets it.
#[must_use]
pub fn env_value<'a>(env: &'a str, key: &str) -> Option<Cow<'a, str>> {
    env.lines()
        .rev()
        .find_map(|line| assigned_value(line, key))
        .map(dotenv_value)
}

/// Whether `key` can name an environment variable: an ASCII letter or `_`,
/// then ASCII letters, digits or `_`.
#[must_use]
pub fn is_valid_env_key(key: &str) -> bool {
    let mut chars = key.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// `env` with each `(key, value)` written as `KEY=value`: the last active
/// assignment of the key is replaced, keeping its line ending and any
/// `export ` prefix, and an absent key is appended on a new line. A value that
/// holds whitespace or a `#`, or starts with a quote, is quoted.
#[must_use]
pub fn set_env_values(env: &str, pairs: &[(&str, &str)]) -> String {
    let mut lines: Vec<String> = env.split_inclusive('\n').map(str::to_owned).collect();
    for (key, value) in pairs {
        let entry = format!("{key}={}", quoted(value));
        let found = lines
            .iter_mut()
            .rev()
            .find(|line| assigned_value(line, key).is_some());
        if let Some(line) = found {
            let export = if line.trim_start().starts_with(EXPORT) {
                EXPORT
            } else {
                ""
            };
            *line = format!("{export}{entry}{}", line_ending(line));
        } else {
            append_env_line(&mut lines, &entry);
        }
    }
    lines.concat()
}

const EXPORT: &str = "export ";

/// The raw text after `=` when `line` is an active assignment of `key`.
fn assigned_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let line = line.trim();
    let line = line.strip_prefix(EXPORT).unwrap_or(line);
    let (name, value) = line.split_once('=')?;
    (name.trim() == key).then_some(value)
}

/// A `.env` value with its quotes and any trailing ` # comment` removed. A `#`
/// inside quotes, or one not preceded by whitespace, is part of the value.
fn dotenv_value(raw: &str) -> Cow<'_, str> {
    let raw = raw.trim();
    if let Some(rest) = raw.strip_prefix('"') {
        return double_quoted(rest);
    }
    if let Some(rest) = raw.strip_prefix('\'') {
        return Cow::Borrowed(rest.split_once('\'').map_or(rest, |(inner, _)| inner));
    }
    let end = raw
        .char_indices()
        .find(|&(i, c)| {
            c == '#'
                && raw
                    .get(..i)
                    .is_some_and(|before| before.ends_with(char::is_whitespace))
        })
        .map_or(raw.len(), |(i, _)| i);
    Cow::Borrowed(raw.get(..end).unwrap_or(raw).trim_end())
}

/// The value in `rest`, the text after an opening `"`, up to the first quote
/// that is not escaped. `\\`, `\"`, `\$` and the usual control escapes are
/// decoded as Laravel does; any other backslash is kept.
fn double_quoted(rest: &str) -> Cow<'_, str> {
    if !rest.contains('\\') {
        return Cow::Borrowed(rest.split_once('"').map_or(rest, |(inner, _)| inner));
    }
    let mut out = String::with_capacity(rest.len());
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => break,
            '\\' => match chars.next() {
                Some(escaped @ ('"' | '\\' | '$')) => out.push(escaped),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                other => {
                    out.push('\\');
                    out.extend(other);
                }
            },
            other => out.push(other),
        }
    }
    Cow::Owned(out)
}

/// `value` ready to follow `KEY=`. Double quotes are preferred because they
/// keep `${OTHER}` references working; single quotes hold a value that itself
/// contains a `"` or `\`.
fn quoted(value: &str) -> String {
    let needs_quotes =
        value.starts_with(['"', '\'']) || value.contains(|c: char| c.is_whitespace() || c == '#');
    if !needs_quotes {
        return value.to_owned();
    }
    if !value.contains(['"', '\\']) {
        return format!("\"{value}\"");
    }
    if !value.contains('\'') {
        return format!("'{value}'");
    }
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn line_ending(line: &str) -> &'static str {
    if line.ends_with("\r\n") {
        "\r\n"
    } else if line.ends_with('\n') {
        "\n"
    } else {
        ""
    }
}

/// Append `entry` as a new line, using CRLF when the file already does and
/// terminating an unterminated last line first.
fn append_env_line(lines: &mut Vec<String>, entry: &str) {
    let newline = if lines.iter().any(|l| l.ends_with("\r\n")) {
        "\r\n"
    } else {
        "\n"
    };
    if let Some(last) = lines.last_mut() {
        if !last.ends_with('\n') {
            last.push_str(newline);
        }
    }
    lines.push(format!("{entry}{newline}"));
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn env_value_table() {
        let cases: &[(&str, &str, Option<&str>)] = &[
            ("plain", "A=1\n", Some("1")),
            ("export", "export A=1\n", Some("1")),
            ("spaces around equals", "A = 1\n", Some("1")),
            ("export with spaces", "export A = 1\n", Some("1")),
            ("commented out", "# A=1\n", None),
            ("trailing comment", "A=1 # one\n", Some("1")),
            ("hash in the value", "A=x#y\n", Some("x#y")),
            ("double quotes", "A=\"x y\"\n", Some("x y")),
            ("single quotes", "A='x # y'\n", Some("x # y")),
            ("last wins", "A=1\nA=2\n", Some("2")),
            ("crlf", "A=1\r\nB=2\r\n", Some("1")),
            ("no final newline", "B=2\nA=1", Some("1")),
            ("empty value", "A=\n", Some("")),
            (
                "escaped quote",
                r#"A="it's \"y\" # z""#,
                Some(r#"it's "y" # z"#),
            ),
            ("escaped backslash", r#"A="C:\\x\\" # one"#, Some(r"C:\x\")),
            ("unknown escape", r#"A="a\d""#, Some(r"a\d")),
            ("backslash in single quotes", r"A='a\\b'", Some(r"a\\b")),
            ("backslash without quotes", r"A=a\\b", Some(r"a\\b")),
            ("longer key", "AB=1\n", None),
            ("absent", "", None),
        ];
        for (label, env, want) in cases {
            assert_eq!(env_value(env, "A").as_deref(), *want, "{label}");
        }
    }

    #[test]
    fn set_env_values_table() {
        type Case<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], &'a str);
        let cases: &[Case] = &[
            (
                "export is kept",
                "export A=0\n",
                &[("A", "1")],
                "export A=1\n",
            ),
            ("spaces around equals", "A = 0\n", &[("A", "1")], "A=1\n"),
            (
                "last duplicate is replaced",
                "A=0\nB=0\nA=0\n",
                &[("A", "1")],
                "A=0\nB=0\nA=1\n",
            ),
            (
                "last duplicate in another form",
                "A=0\nexport A = 0\n",
                &[("A", "1")],
                "A=0\nexport A=1\n",
            ),
            (
                "commented duplicate is skipped",
                "A=0\n# A=9\n",
                &[("A", "1")],
                "A=1\n# A=9\n",
            ),
            (
                "crlf",
                "export A=0\r\nB=0\r\n",
                &[("A", "1"), ("C", "2")],
                "export A=1\r\nB=0\r\nC=2\r\n",
            ),
            (
                "missing final newline on replace",
                "B=0\nA = 0",
                &[("A", "1")],
                "B=0\nA=1",
            ),
            (
                "missing final newline on append",
                "B=0",
                &[("A", "1")],
                "B=0\nA=1\n",
            ),
            ("space is quoted", "A=0\n", &[("A", "x y")], "A=\"x y\"\n"),
            ("hash is quoted", "", &[("A", "/x#y")], "A=\"/x#y\"\n"),
            (
                "inner double quote uses single quotes",
                "",
                &[("A", "x \"y\"")],
                "A='x \"y\"'\n",
            ),
            (
                "both quotes are escaped",
                "",
                &[("A", "it's \"y\"")],
                "A=\"it's \\\"y\\\"\"\n",
            ),
            ("leading quote", "", &[("A", "\"x")], "A='\"x'\n"),
            ("empty value", "A=0\n", &[("A", "")], "A=\n"),
        ];
        for (label, env, pairs, want) in cases {
            assert_eq!(set_env_values(env, pairs), *want, "{label}");
        }
    }

    #[test]
    fn written_values_read_back() {
        for value in [
            "plain",
            "x y",
            "/a b/c#d",
            "say \"hi\" now",
            "it's \"y\" \\ z",
            "ends with \\",
            "\"quoted\"",
            "'quoted'",
            "'",
            "a\"b",
            r"C:\new",
            "",
        ] {
            let env = set_env_values("export A = old # note\n", &[("A", value)]);
            assert_eq!(env_value(&env, "A").as_deref(), Some(value), "{env}");
        }
    }

    #[test]
    fn is_valid_env_key_table() {
        let cases: &[(&str, bool)] = &[
            ("APP_URL", true),
            ("_x1", true),
            ("", false),
            ("1A", false),
            ("A-B", false),
            ("A B", false),
            ("A=B", false),
            ("É", false),
        ];
        for (key, want) in cases {
            assert_eq!(is_valid_env_key(key), *want, "{key:?}");
        }
    }
}
