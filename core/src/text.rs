use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;
use unicode_script::{Script, UnicodeScript};
use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Token {
    pub term: String,
    pub start: u32,
    pub end: u32,
    pub position: u32,
}

pub fn analyze(text: &str) -> Vec<Token> {
    let mut analyzer = Analyzer::default();
    let mut offset = 0u32;
    for segment in text.split_word_bounds() {
        let length = segment.chars().count() as u32;
        if segment.chars().any(char::is_alphanumeric) {
            analyzer.segment(segment, offset);
        } else {
            analyzer.flush_run();
        }
        offset += length;
    }
    analyzer.flush_run();
    analyzer.tokens
}

pub fn normalize(text: &str) -> String {
    let decomposed = fold_marks(text.nfkd());
    let folded = caseless::default_case_fold_str(&decomposed);
    fold_marks(folded.nfkd()).nfc().collect()
}

#[derive(Default)]
struct Analyzer {
    tokens: Vec<Token>,
    run: Vec<Grapheme>,
    position: u32,
}

struct Grapheme {
    text: String,
    start: u32,
    end: u32,
}

impl Analyzer {
    fn segment(&mut self, segment: &str, offset: u32) {
        let mut cursor = offset;
        let mut word = String::new();
        let mut word_start = offset;
        for grapheme in segment.graphemes(true) {
            let length = grapheme.chars().count() as u32;
            let start = cursor;
            cursor += length;
            if grapheme.chars().next().is_some_and(is_cjk) {
                self.flush_word(&mut word, word_start, start);
                if self.run.last().is_some_and(|last| last.end != start) {
                    self.flush_run();
                }
                self.run.push(Grapheme {
                    text: grapheme.to_owned(),
                    start,
                    end: cursor,
                });
            } else {
                if word.is_empty() {
                    self.flush_run();
                    word_start = start;
                }
                word.push_str(grapheme);
            }
        }
        self.flush_word(&mut word, word_start, cursor);
    }

    fn flush_word(&mut self, word: &mut String, start: u32, end: u32) {
        if !word.is_empty() {
            self.emit(word, start, end);
            word.clear();
        }
    }

    fn flush_run(&mut self) {
        let run = std::mem::take(&mut self.run);
        match run.as_slice() {
            [] => {}
            [single] => self.emit(&single.text, single.start, single.end),
            pairs => {
                for pair in pairs.windows(2) {
                    let text = format!("{}{}", pair[0].text, pair[1].text);
                    self.emit(&text, pair[0].start, pair[1].end);
                }
            }
        }
    }

    fn emit(&mut self, text: &str, start: u32, end: u32) {
        let term = normalize(text);
        if term.chars().any(char::is_alphanumeric) {
            self.tokens.push(Token {
                term,
                start,
                end,
                position: self.position,
            });
            self.position += 1;
        }
    }
}

fn fold_marks(chars: impl Iterator<Item = char>) -> String {
    let mut out = String::new();
    let mut strip_marks = true;
    for c in chars {
        if is_combining_mark(c) {
            if !strip_marks {
                out.push(c);
            }
            continue;
        }
        if is_ignorable(c) {
            continue;
        }
        strip_marks = matches!(
            c.script(),
            Script::Latin | Script::Greek | Script::Cyrillic | Script::Common
        );
        match special_fold(c) {
            Some(folded) => out.push_str(folded),
            None => out.push(c),
        }
    }
    out
}

fn is_ignorable(c: char) -> bool {
    matches!(
        c,
        '\'' | '\u{2019}'
            | '\u{02BC}'
            | '\u{00AD}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2060}'
            | '\u{FEFF}'
            | '\u{FE00}'..='\u{FE0F}'
    )
}

fn special_fold(c: char) -> Option<&'static str> {
    Some(match c {
        'ø' | 'Ø' => "o",
        'ł' | 'Ł' => "l",
        'đ' | 'Đ' | 'ð' | 'Ð' => "d",
        'ħ' | 'Ħ' => "h",
        'ı' => "i",
        'æ' | 'Æ' => "ae",
        'œ' | 'Œ' => "oe",
        'þ' | 'Þ' => "th",
        _ => return None,
    })
}

fn is_cjk(c: char) -> bool {
    matches!(
        c.script(),
        Script::Han | Script::Hiragana | Script::Katakana | Script::Hangul | Script::Bopomofo
    ) || matches!(c, '\u{30FC}' | '\u{FF70}' | '\u{3005}' | '\u{3007}')
}
