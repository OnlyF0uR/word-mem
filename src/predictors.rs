#[derive(Debug)]
struct InferencePredictor {
    word: String,
    deep_processing: bool,
}

impl InferencePredictor {
    pub fn new(word: String, deep_processing: bool) -> Self {
        InferencePredictor {
            word,
            deep_processing,
        }
    }

    pub fn infer(&self) -> f32 {
        // TODO: Infer memorability on the basis of this word
        0.0
    }
}
