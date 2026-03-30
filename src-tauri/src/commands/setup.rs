use crate::error::{AppError, Result};
use crate::series;
use crate::state::{AppState, Condition, Participant, Phase};
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesData {
    pub letters: Vec<char>,
    pub responses: Vec<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DigitTrainingData {
    pub digits: Vec<char>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LetterTrainingData {
    pub letters: Vec<char>,
}

/// Set participant info for training/pretest phase
#[tauri::command]
pub fn set_participant(
    state: State<'_, AppState>,
    name: String,
    number: String,
    age: String,
    sex: String,
) -> Result<()> {
    let participant = Participant {
        name,
        number,
        age,
        sex,
    };
    *state.participant.lock().map_err(|_| AppError::LockPoisoned)? = Some(participant);
    *state.phase.lock().map_err(|_| AppError::LockPoisoned)? = Phase::GeneralInstructions;
    Ok(())
}

/// Set participant info for main experiment
#[tauri::command]
pub fn set_experiment_params(
    state: State<'_, AppState>,
    name: String,
    number: String,
    age: String,
    sex: String,
    condition: String,
    std_value: f64,
) -> Result<()> {
    let participant = Participant {
        name,
        number,
        age,
        sex,
    };
    let cond = match condition.to_uppercase().as_str() {
        "HCL" => Condition::HCL,
        "LCL" => Condition::LCL,
        _ => return Err(AppError::Custom("Condition must be HCL or LCL".into())),
    };
    *state.participant.lock().map_err(|_| AppError::LockPoisoned)? = Some(participant);
    *state.condition.lock().map_err(|_| AppError::LockPoisoned)? = Some(cond);
    *state.std_value.lock().map_err(|_| AppError::LockPoisoned)? = std_value;
    *state.phase.lock().map_err(|_| AppError::LockPoisoned)? = Phase::ExperimentInstructions;
    Ok(())
}

/// Get current phase
#[tauri::command]
pub fn get_phase(state: State<'_, AppState>) -> Result<Phase> {
    let phase = state.phase.lock().map_err(|_| AppError::LockPoisoned)?;
    Ok(phase.clone())
}

/// Advance to next phase (called by frontend after instruction screens)
#[tauri::command]
pub fn advance_phase(state: State<'_, AppState>) -> Result<Phase> {
    let mut phase = state.phase.lock().map_err(|_| AppError::LockPoisoned)?;
    let next = match &*phase {
        Phase::GeneralInstructions => Phase::DigitTraining { round: 1 },
        Phase::DigitTraining { round: 1 } => Phase::DigitTrainingPause,
        Phase::DigitTrainingPause => Phase::DigitTraining { round: 2 },
        Phase::DigitTraining { round: _ } => Phase::LetterInstructions,
        Phase::LetterInstructions => Phase::LetterTraining { round: 1 },
        Phase::LetterTraining { round: 1 } => Phase::LetterTrainingPause,
        Phase::LetterTrainingPause => Phase::LetterTraining { round: 2 },
        Phase::LetterTraining { round: _ } => Phase::CombinedInstructions,
        Phase::CombinedInstructions => Phase::LearningLoop,
        Phase::LearningLoop => Phase::PretestTransition,
        Phase::PretestTransition => Phase::Pretest,
        Phase::ExperimentInstructions => Phase::Experiment,
        other => other.clone(),
    };
    *phase = next.clone();
    Ok(next)
}

/// Get digit training data
#[tauri::command]
pub fn get_digit_training(round: u8) -> Result<DigitTrainingData> {
    let digits = if round == 1 {
        series::DIGIT_TRAINING_1.to_vec()
    } else {
        series::DIGIT_TRAINING_2.to_vec()
    };
    Ok(DigitTrainingData { digits })
}

/// Get letter training data
#[tauri::command]
pub fn get_letter_training(round: u8) -> Result<LetterTrainingData> {
    let letters = if round == 1 {
        series::LETTER_TRAINING_1.to_vec()
    } else {
        series::LETTER_TRAINING_2.to_vec()
    };
    Ok(LetterTrainingData { letters })
}

/// Get a random series for combined training/pretest/experiment
#[tauri::command]
pub fn get_random_series() -> Result<SeriesData> {
    use rand::Rng;
    let all = series::all_series();
    let idx = rand::thread_rng().gen_range(0..all.len());
    let s = &all[idx];
    Ok(SeriesData {
        letters: s.letters.to_vec(),
        responses: s.responses.to_vec(),
    })
}

/// Get a random digit (excluding 5)
#[tauri::command]
pub fn get_random_digit() -> Result<char> {
    use rand::Rng;
    let idx = rand::thread_rng().gen_range(0..series::VALID_DIGITS.len());
    Ok(series::VALID_DIGITS[idx])
}

/// Generate a full block of 30 random digits
#[tauri::command]
pub fn get_random_digits(count: usize) -> Result<Vec<char>> {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let digits: Vec<char> = (0..count)
        .map(|_| {
            let idx = rng.gen_range(0..series::VALID_DIGITS.len());
            series::VALID_DIGITS[idx]
        })
        .collect();
    Ok(digits)
}

/// Get STD value
#[tauri::command]
pub fn get_std_value(state: State<'_, AppState>) -> Result<f64> {
    let std_val = state.std_value.lock().map_err(|_| AppError::LockPoisoned)?;
    Ok(*std_val)
}

/// Set STD value
#[tauri::command]
pub fn set_std_value(state: State<'_, AppState>, value: f64) -> Result<()> {
    *state.std_value.lock().map_err(|_| AppError::LockPoisoned)? = value;
    Ok(())
}

/// Get number of repetitions for main experiment
#[tauri::command]
pub fn get_repetitions(state: State<'_, AppState>) -> Result<u32> {
    let std_val = state.std_value.lock().map_err(|_| AppError::LockPoisoned)?;
    Ok((16.0 / *std_val).round() as u32)
}
