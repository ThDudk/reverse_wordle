use std::env;
use reverse_wordle::{most_likely_guesses, possible_guesses};

fn main() {
    let guess = "\
🟨⬜🟨🟨⬜
🟨🟨🟨⬜🟨
🟨🟩🟨🟨🟩
🟩🟩🟩🟩🟩".to_string();
    let answer = "SLATE".to_string();

    let possibilities = reverse_wordle::most_likely_guesses(guess, answer);

    for (idx, guess) in possibilities.iter().enumerate() {
        println!();
        println!("Guess {}", idx);
        println!("{:?}", guess);
    }
}