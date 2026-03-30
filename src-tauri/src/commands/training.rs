use crate::error::{AppError, Result};
use crate::state::{AppState, BlockResult, Phase, TrialResult};
use serde::{Deserialize, Serialize};
use tauri::State;

/// Submitted block data from frontend
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockSubmission {
    pub series_index: usize,
    pub trials: Vec<TrialSubmission>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialSubmission {
    pub letter: char,
    pub digit: char,
    pub expected_letter_match: bool,
    pub participant_pressed_letter: bool,
    pub digit_response: Option<char>,
    pub letter_rt_ms: Option<f64>,
    pub digit_rt_ms: Option<f64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceResult {
    pub performance: f64,
    pub answer_letter: f64,
    pub answer_letter_type1: f64,
    pub answer_letter_type2: f64,
    pub answer_number_mean: f64,
    pub passed: bool, // >= 0.85
}

/// Calculate performance from a block submission
fn calculate_performance(trials: &[TrialSubmission]) -> PerformanceResult {
    let mut hits = 0u32; // pressed when should press (both true)
    let mut total_targets = 0u32; // expected match = true
    let mut correct_rejections = 0u32; // didn't press when shouldn't (both false)
    let mut total_non_targets = 0u32; // expected match = false
    let mut digit_correct_count = 0u32;

    for trial in trials {
        if trial.expected_letter_match {
            total_targets += 1;
            if trial.participant_pressed_letter {
                hits += 1;
            }
        } else {
            total_non_targets += 1;
            if !trial.participant_pressed_letter {
                correct_rejections += 1;
            }
        }

        // Check digit response
        let digit_val = trial.digit.to_digit(10).unwrap_or(0);
        let is_even = digit_val % 2 == 0;
        let digit_ok = match trial.digit_response {
            Some('2') => is_even,
            Some('3') => !is_even,
            _ => false,
        };
        if digit_ok {
            digit_correct_count += 1;
        }
    }

    let type1 = if total_targets > 0 {
        hits as f64 / total_targets as f64
    } else {
        0.0
    };
    let type2 = if total_non_targets > 0 {
        correct_rejections as f64 / total_non_targets as f64
    } else {
        0.0
    };

    let answer_letter = type1 * 0.65 + type2 * 0.35;
    let answer_number_mean = if !trials.is_empty() {
        digit_correct_count as f64 / trials.len() as f64
    } else {
        0.0
    };
    let performance = answer_letter * 0.65 + answer_number_mean * 0.35;

    PerformanceResult {
        performance,
        answer_letter,
        answer_letter_type1: type1,
        answer_letter_type2: type2,
        answer_number_mean,
        passed: performance > 0.85,
    }
}

/// Submit a learning loop block and check if performance > 85%
#[tauri::command]
pub fn submit_learning_block(
    state: State<'_, AppState>,
    block: BlockSubmission,
) -> Result<PerformanceResult> {
    let perf = calculate_performance(&block.trials);

    if perf.passed {
        // Move to pretest transition
        *state.phase.lock().map_err(|_| AppError::LockPoisoned)? = Phase::PretestTransition;
    }

    Ok(perf)
}

/// Pretest state tracked in the backend
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PretestResult {
    pub performance: f64,
    pub passed: bool,
    pub consecutive_errors: u32,
    pub accumulated_errors: u32,
    pub current_std: f64,
    pub pretest_complete: bool,
    pub pretest_hcl: Option<f64>,
}

/// Submit a pretest block
#[tauri::command]
pub fn submit_pretest_block(
    state: State<'_, AppState>,
    block: BlockSubmission,
    consecutive_errors: u32,
    accumulated_errors: u32,
) -> Result<PretestResult> {
    let perf = calculate_performance(&block.trials);
    let mut std_val = state.std_value.lock().map_err(|_| AppError::LockPoisoned)?;

    let mut new_consec = consecutive_errors;
    let mut new_accum = accumulated_errors;
    let mut pretest_complete = false;
    let mut pretest_hcl: Option<f64> = None;

    if perf.performance >= 0.85 {
        // Success: decrease STD
        *std_val -= 0.1;
        new_consec = 0;
    } else {
        // Failure: keep STD, count error
        new_consec += 1;
        new_accum += 1;
    }

    // Check stopping conditions
    if new_consec >= 3 {
        pretest_hcl = Some(*std_val + 0.1);
        pretest_complete = true;
    } else if new_accum >= 5 {
        pretest_hcl = Some(*std_val);
        pretest_complete = true;
    }

    if pretest_complete {
        if let Some(hcl) = pretest_hcl {
            *state.pretest_hcl.lock().map_err(|_| AppError::LockPoisoned)? = Some(hcl);
            *state.phase.lock().map_err(|_| AppError::LockPoisoned)? =
                Phase::PretestComplete { hcl };
        }
    }

    Ok(PretestResult {
        performance: perf.performance,
        passed: perf.passed,
        consecutive_errors: new_consec,
        accumulated_errors: new_accum,
        current_std: *std_val,
        pretest_complete,
        pretest_hcl,
    })
}
