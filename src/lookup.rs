use csv::Reader;
use once_cell::sync::OnceCell;
use std::collections::HashMap;

// Global instance to store loaded features
static WORD_FEATURES: OnceCell<HashMap<String, WordFeatures>> = OnceCell::new();

// We need to import the data files and processing the individual csv data
// and unify them in memory so we can perform lookups
#[derive(Debug, Clone)]
pub struct WordFeatures {
    pub length: usize,    // number of characters
    pub syllables: usize, // heuristic syllable count

    // frequency / exposure
    pub freq_per_mil: f32, // from frequency CSV
    pub disp: f32,         // contextual diversity (e.g., range / max range)

    // concreteness
    pub concreteness_mean: f32, // Conc.M
    pub concreteness_sd: f32,   // Conc.SD
    pub percent_known: f32,     // Percent_known
    pub dominant_pos: f32,      // Dom_Pos encoded: 0=unknown, 1=Noun, 2=Verb, 3=Adjective, 4=Adverb

    // valence / arousal
    pub valence_mean: f32, // V.Mean.Sum
    pub arousal_mean: f32, // A.Mean.Sum

    pub animacy: f32,                  // 0 for inanimate, 1 for animate
    pub recognition_memorability: f32, // Recognition memorability
    pub recall_memorability: f32,      // Free recall memorability

    // completeness tracking
    pub is_complete: bool, // true if word appeared in all 3 datasets
}

impl WordFeatures {
    /// Create a new WordFeatures instance with default values
    fn new(word: &str) -> Self {
        WordFeatures {
            length: word.len(),
            syllables: syllable_count(word),
            freq_per_mil: 0.0,
            disp: 0.0,
            concreteness_mean: 0.0,
            concreteness_sd: 0.0,
            percent_known: 0.0,
            dominant_pos: 0.0,
            valence_mean: 0.0,
            arousal_mean: 0.0,
            animacy: 0.0,
            recognition_memorability: 0.0,
            recall_memorability: 0.0,
            is_complete: false,
        }
    }
}

/// Helper struct to track which datasets a word appeared in
#[derive(Default)]
struct DatasetPresence {
    in_frequency: bool,
    in_concreteness: bool,
    in_valence: bool,
    in_memorability: bool,
}

impl DatasetPresence {
    // TODO: Account for memorability scores
    fn is_complete(&self) -> bool {
        self.in_frequency && self.in_concreteness && self.in_valence
    }
}

/// Encode part of speech tag to f32 for neural network training
fn encode_pos(pos: &str) -> f32 {
    match pos {
        "Noun" => 1.0,
        "Verb" => 2.0,
        "Adjective" => 3.0,
        "Adverb" => 4.0,
        "0" | "" => 0.0,
        _ => 0.0, // Unknown POS types default to 0
    }
}

// TODO: Make this function write the final result as .csv and .bin, which would represent
// the joint information of all these datasets. Then if that file is present, load
// it immediately by it's binary representation.
fn load_features(
    freq_path: &str,
    conc_path: &str,
    valence_path: &str,
) -> HashMap<String, WordFeatures> {
    let mut features_map: HashMap<String, WordFeatures> = HashMap::new();
    let mut presence_map: HashMap<String, DatasetPresence> = HashMap::new();

    // 1. Load frequency CSV
    let mut rdr = Reader::from_path(freq_path).unwrap();
    for result in rdr.records() {
        let record = result.unwrap();
        let word = record.get(1).unwrap().to_lowercase();
        let freq_per_mil: f32 = record.get(4).unwrap_or("0").parse().unwrap_or(0.0);
        let disp: f32 = record.get(8).unwrap_or("0").parse().unwrap_or(0.0);

        let features = features_map
            .entry(word.clone())
            .or_insert_with(|| WordFeatures::new(&word));

        features.freq_per_mil = freq_per_mil;
        features.disp = disp;

        presence_map.entry(word).or_default().in_frequency = true;
    }

    // 2. Load concreteness CSV
    let mut rdr = Reader::from_path(conc_path).unwrap();
    for result in rdr.records() {
        let record = result.unwrap();
        let word = record.get(0).unwrap().to_lowercase();
        let conc_mean: f32 = record.get(2).unwrap_or("0").parse().unwrap_or(0.0);
        let conc_sd: f32 = record.get(3).unwrap_or("0").parse().unwrap_or(0.0);
        let percent_known: f32 = record.get(6).unwrap_or("0").parse().unwrap_or(0.0);
        let pos_str = record.get(8).unwrap_or("0");
        let dominant_pos = encode_pos(pos_str);

        let features = features_map
            .entry(word.clone())
            .or_insert_with(|| WordFeatures::new(&word));

        features.concreteness_mean = conc_mean;
        features.concreteness_sd = conc_sd;
        features.percent_known = percent_known;
        features.dominant_pos = dominant_pos;

        presence_map.entry(word).or_default().in_concreteness = true;
    }

    // 3. Load valence CSV
    let mut rdr = Reader::from_path(valence_path).unwrap();
    for result in rdr.records() {
        let record = result.unwrap();
        let word = record.get(0).unwrap().to_lowercase();
        let valence: f32 = record.get(1).unwrap_or("0").parse().unwrap_or(0.0);
        let arousal: f32 = record.get(4).unwrap_or("0").parse().unwrap_or(0.0);

        let features = features_map
            .entry(word.clone())
            .or_insert_with(|| WordFeatures::new(&word));

        features.valence_mean = valence;
        features.arousal_mean = arousal;

        presence_map.entry(word).or_default().in_valence = true;
    }

    // TODO: 4. Load memorability CSV (+ animacy)
    // for now just set memorability to .5
    // let mut rdr = Reader::from_path(memorability_path).unwrap();
    // for result in rdr.records() {
    //     let record = result.unwrap();
    //     let word = record.get(0).unwrap().to_lowercase();
    //     let memorability: f32 = record.get(1).unwrap_or("0").parse().unwrap_or(0.0);

    //     let features = features_map
    //         .entry(word.clone())
    //         .or_insert_with(|| WordFeatures::new(&word));

    //     features.memorability_mean = memorability;

    //     presence_map.entry(word).or_default().in_memorability = true;
    // }

    // Mark words as complete if they appeared in all 3 datasets
    for (word, features) in features_map.iter_mut() {
        if let Some(presence) = presence_map.get(word) {
            features.is_complete = presence.is_complete();
        }
    }

    features_map
}

/// Initialize the global features instance
pub fn init_global_features(
    freq_path: &str,
    conc_path: &str,
    valence_path: &str,
) -> Result<(), String> {
    let features = load_features(freq_path, conc_path, valence_path);
    WORD_FEATURES
        .set(features)
        .map_err(|_| "Global features already initialized".to_string())
}

/// Get a reference to the global features
pub fn get_global_features() -> Option<&'static HashMap<String, WordFeatures>> {
    WORD_FEATURES.get()
}

/// Perform lookup on the global features
///
/// # Arguments
/// * `word` - The word to lookup
/// * `is_complete` - If true, only return features for words that appeared in all 3 datasets
///
/// # Returns
/// * `Some(WordFeatures)` if the word is found and meets the completeness requirement
/// * `None` if the word is not found or doesn't meet the completeness requirement
pub fn lookup(word: &str, is_complete: bool) -> Option<WordFeatures> {
    let features = WORD_FEATURES.get()?;
    let word_lower = word.to_lowercase();

    if let Some(feature) = features.get(&word_lower) {
        // If is_complete is true, only return if the word appeared in all datasets
        if is_complete && !feature.is_complete {
            return None;
        }
        Some(feature.clone())
    } else {
        None
    }
}

/// Get all words that meet the completeness requirement
pub fn get_all_words(is_complete: bool) -> Vec<(String, WordFeatures)> {
    let features = match WORD_FEATURES.get() {
        Some(f) => f,
        None => return Vec::new(),
    };

    features
        .iter()
        .filter(|(_, feature)| !is_complete || feature.is_complete)
        .map(|(word, feature)| (word.clone(), feature.clone()))
        .collect()
}

/// Count how many words meet the completeness requirement
pub fn count_words(is_complete: bool) -> usize {
    let features = match WORD_FEATURES.get() {
        Some(f) => f,
        None => return 0,
    };

    if is_complete {
        features.values().filter(|f| f.is_complete).count()
    } else {
        features.len()
    }
}

fn syllable_count(word: &str) -> usize {
    let vowels = "aeiouy";
    let mut count = 0;
    let mut prev_was_vowel = false;
    for c in word.chars() {
        let is_vowel = vowels.contains(c);
        if is_vowel && !prev_was_vowel {
            count += 1;
        }
        prev_was_vowel = is_vowel;
    }
    if count == 0 { 1 } else { count }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lookup() {
        let features = load_features(
            "data/COCA_WordFrequency_Top5000.csv",
            "data/brysbaert_2014_concreteness.csv",
            "data/warriner_2013_valence.csv",
        );

        let word = features.get("happy").unwrap();
        assert_eq!(word.length, 5);
        assert_eq!(word.syllables, 2);
        assert_eq!(word.freq_per_mil, 171.77);
        assert_eq!(word.disp, 0.98);
        assert_eq!(word.concreteness_mean, 2.56);
        assert_eq!(word.concreteness_sd, 1.78);
        assert_eq!(word.percent_known, 1.0);
        assert_eq!(word.dominant_pos, 3.0);
        assert_eq!(word.valence_mean, 8.47);
        assert_eq!(word.arousal_mean, 6.05);
        assert_eq!(word.is_complete, true);
    }

    #[test]
    fn test_emotional_consistency() {
        let features = load_features(
            "data/COCA_WordFrequency_Top5000.csv",
            "data/brysbaert_2014_concreteness.csv",
            "data/warriner_2013_valence.csv",
        );

        let positive_word = features.get("happy").unwrap();
        assert!(positive_word.is_complete);
        // println!("Positive word: {:?}", positive_word);
        let negative_word = features.get("sad").unwrap();
        assert!(negative_word.is_complete);
        // println!("Negative word: {:?}", negative_word);
        let neutral_word = features.get("chair").unwrap();
        assert!(neutral_word.is_complete);
        // println!("Neutral word: {:?}", neutral_word);

        // Positive higher valence than negative
        assert!(positive_word.valence_mean > negative_word.valence_mean);
        // Neutral also higher valence than negative
        assert!(neutral_word.valence_mean > negative_word.valence_mean);
        // Yet neutral also lower than positive
        assert!(neutral_word.valence_mean < positive_word.valence_mean);

        // We expect neutral to have the least arousal
        assert!(neutral_word.arousal_mean < positive_word.arousal_mean);
        assert!(neutral_word.arousal_mean < negative_word.arousal_mean);
    }
}
