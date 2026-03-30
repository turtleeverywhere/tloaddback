use serde::{Deserialize, Serialize};
use std::sync::Mutex;

/// Participant metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Participant {
    pub name: String,
    pub number: String,
    pub age: String,
    pub sex: String, // "1" = Men, "2" = Women
}

/// Experiment condition
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Condition {
    HCL,
    LCL,
}

impl std::fmt::Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Condition::HCL => write!(f, "HCL"),
            Condition::LCL => write!(f, "LCL"),
        }
    }
}

/// What phase the app is currently in
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    /// Collecting participant info for training/pretest
    ParticipantInput,
    /// General instructions
    GeneralInstructions,
    /// Digit training
    DigitTraining { round: u8 },
    /// Digit training pause
    DigitTrainingPause,
    /// Letter instructions
    LetterInstructions,
    /// Letter training
    LetterTraining { round: u8 },
    /// Letter training pause
    LetterTrainingPause,
    /// Combined instructions
    CombinedInstructions,
    /// Learning loop (combined letter+digit, must reach >85%)
    LearningLoop,
    /// Transition to pretest
    PretestTransition,
    /// Pretest phase
    Pretest,
    /// Pretest complete - show results
    PretestComplete { hcl: f64 },
    /// Main experiment input (participant info + STD + condition)
    ExperimentInput,
    /// Main experiment instructions
    ExperimentInstructions,
    /// Main experiment running
    Experiment,
    /// Experiment complete
    ExperimentComplete,
}

/// A single trial result
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialResult {
    pub letter: char,
    pub digit: char,
    pub expected_letter_match: bool,
    pub participant_pressed_letter: bool,
    pub digit_correct: bool,
    pub letter_rt_ms: Option<f64>,
    pub digit_rt_ms: Option<f64>,
    pub digit_response: Option<char>, // '2' or '3' or None
}

/// Block result (30 trials)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockResult {
    pub series_index: usize,
    pub trials: Vec<TrialResult>,
    pub performance: f64,
    pub answer_letter_type1: f64,
    pub answer_letter_type2: f64,
    pub answer_number_mean: f64,
}

/// App state managed by Tauri
pub struct AppState {
    pub participant: Mutex<Option<Participant>>,
    pub phase: Mutex<Phase>,
    pub pretest_hcl: Mutex<Option<f64>>,
    pub experiment_results: Mutex<Vec<BlockResult>>,
    pub condition: Mutex<Option<Condition>>,
    pub std_value: Mutex<f64>,
    pub output_dir: Mutex<String>,
}

impl Default for AppState {
    fn default() -> Self {
        let output_dir = dirs::document_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join("TloadDback_Results")
            .to_string_lossy()
            .to_string();

        Self {
            participant: Mutex::new(None),
            phase: Mutex::new(Phase::ParticipantInput),
            pretest_hcl: Mutex::new(None),
            experiment_results: Mutex::new(Vec::new()),
            condition: Mutex::new(None),
            std_value: Mutex::new(1.4),
            output_dir: Mutex::new(output_dir),
        }
    }
}
