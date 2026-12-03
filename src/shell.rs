//! POSIX shell words, both ways: [`shell_word`] quotes a string as one word for a
//! command temper writes, and [`command_words`] undoes the quoting of a command
//! something else wrote. Words only: nothing is run, expanded or tracked across `cd`.

use std::borrow::Cow;

/// `word` as one POSIX shell word: bare when every byte is one no shell treats specially
/// (so `temper` and `./node_modules/.bin/temper` render as written), single-quoted
/// otherwise, with each embedded `'` closed, escaped and reopened.
pub(crate) fn shell_word(word: &str) -> Cow<'_, str> {
    let bare = !word.is_empty()
        && word
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_./+@%:=,".contains(&b));
    if bare {
        Cow::Borrowed(word)
    } else {
        Cow::Owned(format!("'{}'", word.replace('\'', "'\\''")))
    }
}

/// The literal words of `command`, each with its quoting undone, in order.
///
/// A word the shell would expand (an unquoted glob or brace, a leading `~`, any `$` or
/// backtick outside single quotes) is dropped, since its text is not what the shell
/// passes; so is a comment and a here-document's body. Operators (`|`, `&`, `;`, `<`,
/// `>`, parentheses, backticks) separate words and are never words themselves. An
/// unterminated quote ends at the end of the command.
pub(crate) fn command_words(command: &str) -> Vec<String> {
    let chars: Vec<char> = command.chars().collect();
    let mut words = Vec::new();
    let mut word = Word::default();
    let mut heredocs: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        match c {
            ' ' | '\t' => word.finish(&mut words),
            '\n' => {
                word.finish(&mut words);
                for (delimiter, strip_tabs) in heredocs.drain(..) {
                    i = skip_heredoc_body(&chars, i, &delimiter, strip_tabs);
                }
            }
            '#' if word.is_empty() => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            '<' if chars.get(i) == Some(&'<') && chars.get(i + 1) == Some(&'<') => {
                word.finish(&mut words);
                i += 2;
            }
            '<' if chars.get(i) == Some(&'<') => {
                word.finish(&mut words);
                i += 1;
                let strip_tabs = chars.get(i) == Some(&'-');
                if strip_tabs {
                    i += 1;
                }
                while matches!(chars.get(i), Some(' ' | '\t')) {
                    i += 1;
                }
                let mut delimiter = String::new();
                while let Some(&d) = chars.get(i) {
                    if d.is_whitespace() || is_operator(d) {
                        break;
                    }
                    if !matches!(d, '\'' | '"' | '\\') {
                        delimiter.push(d);
                    }
                    i += 1;
                }
                heredocs.push((delimiter, strip_tabs));
            }
            c if is_operator(c) => word.finish(&mut words),
            '\\' => match chars.get(i) {
                Some('\n') => i += 1,
                Some(&next) => {
                    word.push(next);
                    i += 1;
                }
                None => {}
            },
            '\'' => {
                word.started = true;
                while let Some(&q) = chars.get(i) {
                    i += 1;
                    if q == '\'' {
                        break;
                    }
                    word.push(q);
                }
            }
            '"' => {
                word.started = true;
                while let Some(&q) = chars.get(i) {
                    i += 1;
                    match q {
                        '"' => break,
                        '\\' => match chars.get(i) {
                            Some('\n') => i += 1,
                            Some(&e @ ('$' | '`' | '"' | '\\')) => {
                                word.push(e);
                                i += 1;
                            }
                            _ => word.push('\\'),
                        },
                        '$' | '`' => {
                            word.expands = true;
                            word.push(q);
                        }
                        _ => word.push(q),
                    }
                }
            }
            '~' if word.is_empty() => {
                word.expands = true;
                word.push(c);
            }
            '$' | '*' | '?' | '[' | '{' => {
                word.expands = true;
                word.push(c);
            }
            _ => word.push(c),
        }
    }
    word.finish(&mut words);
    words
}

/// Whether `c` is a shell control or redirection character, which ends a word.
fn is_operator(c: char) -> bool {
    matches!(c, '|' | '&' | ';' | '<' | '>' | '(' | ')' | '`')
}

/// The index past a here-document body starting at `i`: past the line equal to
/// `delimiter` (leading tabs stripped for `<<-`), or the end of the command.
fn skip_heredoc_body(chars: &[char], mut i: usize, delimiter: &str, strip_tabs: bool) -> usize {
    while i < chars.len() {
        let end = chars[i..]
            .iter()
            .position(|&c| c == '\n')
            .map_or(chars.len(), |n| i + n);
        let line: String = chars[i..end].iter().collect();
        i = (end + 1).min(chars.len());
        let line = if strip_tabs {
            line.trim_start_matches('\t')
        } else {
            &line
        };
        if line == delimiter {
            break;
        }
    }
    i
}

/// The word being read: its text, whether any of it was quoted (so `''` is a word), and
/// whether the shell would expand it.
#[derive(Default)]
struct Word {
    text: String,
    started: bool,
    expands: bool,
}

impl Word {
    fn push(&mut self, c: char) {
        self.started = true;
        self.text.push(c);
    }

    fn is_empty(&self) -> bool {
        !self.started
    }

    /// End the word, keeping it when it is literal and non-empty.
    fn finish(&mut self, words: &mut Vec<String>) {
        let word = std::mem::take(self);
        if !word.expands && !word.text.is_empty() {
            words.push(word.text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{command_words, shell_word};

    fn words(command: &str) -> Vec<String> {
        command_words(command)
    }

    #[test]
    fn quoting_is_undone_and_operators_separate_words() {
        assert_eq!(
            words(r#"cat 'src/a b.rs' "src/c.rs"|head -n1>out;x\ y&&z"#),
            [
                "cat",
                "src/a b.rs",
                "src/c.rs",
                "head",
                "-n1",
                "out",
                "x y",
                "z"
            ]
        );
        assert_eq!(words(r#"a"b"'c'd"#), ["abcd"]);
        assert_eq!(words("echo \"a\\\"b\\\\c\\d\""), ["echo", "a\"b\\c\\d"]);
        assert_eq!(words("a \\\nb"), ["a", "b"]);
        assert_eq!(
            words("diff <(cat x) y 2>&1"),
            ["diff", "cat", "x", "y", "2", "1"]
        );
    }

    #[test]
    fn expanded_words_comments_and_heredoc_bodies_are_dropped() {
        assert_eq!(
            words("ls $D src/*.rs \"$HOME/x\" ~/y {a,b} `pwd` # src/lib.rs\nok"),
            ["ls", "pwd", "ok"]
        );
        assert_eq!(words("cat '$D' \"*\""), ["cat", "$D", "*"]);
        assert_eq!(
            words("cat <<'EOF' > out\nsrc/lib.rs\nEOF\nnext"),
            ["cat", "out", "next"]
        );
        assert_eq!(
            words("cat <<-END\n\tsrc/lib.rs\n\tEND\nafter"),
            ["cat", "after"]
        );
        assert_eq!(words("cat <<< src/lib.rs"), ["cat", "src/lib.rs"]);
        assert_eq!(
            words("python -c 'open(\"src/lib.rs\")'"),
            ["python", "-c", "open(\"src/lib.rs\")"]
        );
        assert!(words("").is_empty());
        assert!(words("echo '' \"\"").iter().eq(["echo"].iter()));
    }

    #[test]
    fn shell_word_round_trips_through_command_words() {
        for word in ["temper", "./a b/temper", "it's", "$HOME*", ""] {
            let quoted = shell_word(word);
            let expected: Vec<String> = if word.is_empty() {
                Vec::new()
            } else {
                vec![word.to_string()]
            };
            assert_eq!(command_words(&quoted), expected, "{quoted}");
        }
    }
}
