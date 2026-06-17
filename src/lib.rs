use std::cmp::min;
use std::collections::HashMap;
use std::hash::Hash;
use std::str::FromStr;
use regex::Regex;

static WORDLE_WORD_LIST: &'static str = include_str!("words.txt");
static WORD_FREQ_RAW: &'static str = include_str!("word_freq.csv");

pub fn possible_guesses(guesses: String, wordle_answer: String) -> Vec<Vec<&'static str>> {
    let wordle_answer = wordle_answer.to_lowercase();
    let table = GuessesTable::from_shared_text(guesses, wordle_answer);

    println!("{table:?}");

    let mut possible_words: Vec<Vec<&str>> = vec![];

    for (idx, guess) in table.guess_emojis.iter().enumerate() {
        possible_words.push(vec![]);

        for word in WORDLE_WORD_LIST.lines() {
            if table.guess_matches(guess, word) {
                possible_words[idx].push(word);
            }
        }
    }

    possible_words
}

pub fn most_likely_guesses(guesses: String, wordle_answer: String) -> Vec<Vec<&'static str>> {
    let possible_guesses = possible_guesses(guesses, wordle_answer);

    let freq = confidence_from_frequency(possible_guesses);

    freq
}
fn confidence_from_frequency(mut possible_guesses: Vec<Vec<&'static str>>) -> Vec<Vec<&'static str>> {
    let word_freq: HashMap<&str, f64> = WORD_FREQ_RAW.lines().map(|line| {
        let mut split = line.split(",");
        let word = split.next().unwrap();
        let freq = f64::from_str(split.next().unwrap()).unwrap();
        (word, freq)
    }).collect();

    for guess in &mut possible_guesses {
        guess.sort_by(
            |a, b| {
                let a_freq = word_freq.get(a).unwrap_or(&0.0);
                let b_freq = word_freq.get(b).unwrap_or(&0.0);
                a_freq.partial_cmp(b_freq).unwrap().reverse()
            }
        );
    }

    possible_guesses.into_iter()
        .map(|mut guess| guess.drain(0..min(guess.len(), 10)).collect())
        .collect()
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Square {
    Wrong,
    Yellow,
    Green,
}

#[derive(Debug)]
struct GuessesTable {
    pub guess_emojis: Vec<[Square; 5]>,
    pub answer_letters: Vec<char>,
}
impl GuessesTable {
    const VALID_LINE_REGEX: &str = "(?m)^(?:⬜|⬛|🟨|🟩){5}$";

    fn from_shared_text(text: String, answer: String) -> Self {
        let valid_line_regex = Regex::new(Self::VALID_LINE_REGEX).unwrap();
        let valid_lines = valid_line_regex.find_iter(&text).map(|m| m.as_str());

        let mut guess_emojis = Vec::with_capacity(6);

        for line in valid_lines {
            let mut array = [Square::Wrong; 5];

            for (idx, emoji) in line.chars().enumerate() {
                match emoji {
                    '\u{1f7e9}' => { array[idx] = Square::Green } // green square
                    '\u{1f7e8}' => { array[idx] = Square::Yellow } // yellow square
                    _ => {continue} // empty square
                }
            }

            guess_emojis.push(array);
        }

        GuessesTable {
            guess_emojis,
            answer_letters: answer.chars().collect(),
        }
    }

    fn guess_matches(&self, guess: &[Square], word: &str) -> bool {
        *guess == self.to_squares(word)
    }

    fn to_squares(&self, word: &str) -> [Square; 5] {
        let mut array = [Square::Wrong; 5];

        for (idx, letter) in word.chars().enumerate() {
            if letter == self.answer_letters[idx] {
                array[idx] = Square::Green;
            } else if self.answer_letters.contains(&letter) {
                array[idx] = Square::Yellow;
            }
        }

        array
    }
}