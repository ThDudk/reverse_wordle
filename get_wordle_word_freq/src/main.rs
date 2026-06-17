use std::collections::HashSet;
use std::error::Error;
use std::fs;
use std::str::FromStr;
use csv::Writer;

static WORDLE_WORD_LIST: &'static str = include_str!("words.txt");

fn main() -> Result<(), Box<dyn Error>> {
    let freq_list = fs::read_to_string("src/frequency-alpha-alldicts.txt").unwrap();

    let wordle_words = WORDLE_WORD_LIST.lines().collect::<HashSet<&str>>();

    let mut words_with_freq: Vec<(&str, f64)> = vec![];

    for line in freq_list.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();

        let word = parts[1];
        let percent: f64 = f64::from_str(&parts[3].replace("%", "")).unwrap();

        if !wordle_words.contains(&word) {continue}

        words_with_freq.push((word, percent));
    }
    //
    // let total_percent = words_with_freq.iter().map(|(_, percent)| *percent)
    //     .reduce(|acc, i| acc + i).unwrap();
    //
    // let mut words_with_freq = words_with_freq.into_iter().map(|(word, percent)| (word, percent / total_percent)).collect::<Vec<(&str, f64)>>();
    // words_with_freq.sort_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap());

    let mut writer = Writer::from_path("output.csv")?;
    for (word, freq) in words_with_freq {
        writer.write_record(&[word, &freq.to_string()])?;
    }
    writer.flush()?;
    Ok(())
}
