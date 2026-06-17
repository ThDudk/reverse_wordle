# Reverse Wordle

Simple tool that takes a shared NYT Wordle string and attempts to reverse engineer what the guesses could have been (ordered by word frequency).

# Example

```rust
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
// output:
// Guess 0
// ["after", "enter", "ahead", "acted", "tread", "liter", "aptly", "tween", "loser", "lilac"]
// 
// Guess 1
// ["talks", "teens", "talus", "tetra", "laths", "telos", "teers", "assot", "taths", "lesos"]
// 
// Guess 2
// ["allee"]
// 
// Guess 3
// ["slate"]
```