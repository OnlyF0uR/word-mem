use lookup::init_global_features;

mod lookup;
mod predictors;
mod training;

fn main() {
    init_global_features(
        "data/COCA_WordFrequency_Top5000.csv",
        "data/brysbaert_2014_concreteness.csv",
        "data/warriner_2013_valence.csv",
    )
    .expect("Failed to initialize global features");

    // TODO: This
}
