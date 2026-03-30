use crate::error::{AppError, Result};
use crate::state::{AppState, BlockResult, Phase, TrialResult};
use chrono::Local;
use std::fs;
use std::io::Write;
use tauri::State;

use super::training::{BlockSubmission, PerformanceResult};

/// Submit experiment block and store results
#[tauri::command]
pub fn submit_experiment_block(
    state: State<'_, AppState>,
    block: BlockSubmission,
) -> Result<PerformanceResult> {
    // Calculate performance
    let mut hits = 0u32;
    let mut total_targets = 0u32;
    let mut correct_rejections = 0u32;
    let mut total_non_targets = 0u32;
    let mut digit_correct_count = 0u32;

    // Also track error types
    let mut omissions = 0u32; // didn't press when should
    let mut false_alarms = 0u32; // pressed when shouldn't

    let trials: Vec<TrialResult> = block
        .trials
        .iter()
        .map(|t| {
            if t.expected_letter_match {
                total_targets += 1;
                if t.participant_pressed_letter {
                    hits += 1;
                } else {
                    omissions += 1;
                }
            } else {
                total_non_targets += 1;
                if !t.participant_pressed_letter {
                    correct_rejections += 1;
                } else {
                    false_alarms += 1;
                }
            }

            let digit_val = t.digit.to_digit(10).unwrap_or(0);
            let is_even = digit_val % 2 == 0;
            let digit_ok = match t.digit_response {
                Some('2') => is_even,
                Some('3') => !is_even,
                _ => false,
            };
            if digit_ok {
                digit_correct_count += 1;
            }

            TrialResult {
                letter: t.letter,
                digit: t.digit,
                expected_letter_match: t.expected_letter_match,
                participant_pressed_letter: t.participant_pressed_letter,
                digit_correct: digit_ok,
                letter_rt_ms: t.letter_rt_ms,
                digit_rt_ms: t.digit_rt_ms,
                digit_response: t.digit_response,
            }
        })
        .collect();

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
    let omission_rate = if total_targets > 0 {
        omissions as f64 / total_targets as f64
    } else {
        0.0
    };
    let fa_rate = if total_non_targets > 0 {
        false_alarms as f64 / total_non_targets as f64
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

    let block_result = BlockResult {
        series_index: block.series_index,
        trials,
        performance,
        answer_letter_type1: type1,
        answer_letter_type2: type2,
        answer_number_mean,
    };

    state
        .experiment_results
        .lock()
        .map_err(|_| AppError::LockPoisoned)?
        .push(block_result);

    Ok(PerformanceResult {
        performance,
        answer_letter,
        answer_letter_type1: type1,
        answer_letter_type2: type2,
        answer_number_mean,
        passed: performance > 0.85,
    })
}

/// Save all experiment results to files
#[tauri::command]
pub fn save_experiment_results(
    state: State<'_, AppState>,
    begin_time: String,
    end_time: String,
) -> Result<String> {
    let participant = state
        .participant
        .lock()
        .map_err(|_| AppError::LockPoisoned)?;
    let participant = participant
        .as_ref()
        .ok_or_else(|| AppError::Custom("No participant set".into()))?;

    let condition = state
        .condition
        .lock()
        .map_err(|_| AppError::LockPoisoned)?;
    let cond_str = condition
        .as_ref()
        .map(|c| c.to_string())
        .unwrap_or_else(|| "HCL".to_string());

    let results = state
        .experiment_results
        .lock()
        .map_err(|_| AppError::LockPoisoned)?;

    let output_dir = state
        .output_dir
        .lock()
        .map_err(|_| AppError::LockPoisoned)?;

    let base = std::path::Path::new(&*output_dir);

    // Create all subdirectories
    let dirs = [
        "Results_TloadDback_R_given",
        "Results_TloadDback_Performance",
        "Results_TloadDback_Performance_Type_answer",
        "Results_TloadDback_Performance_RTs",
        "Results_TloadDback_Performance_Time",
    ];
    for d in &dirs {
        fs::create_dir_all(base.join(d))?;
    }

    let subj = &participant.name;
    let subj_num = &participant.number;
    let age = &participant.age;
    let sex = &participant.sex;

    // 1. Responses file
    let path1 = base.join(format!(
        "Results_TloadDback_R_given/TloadDback_REPONSES_TASK_{}{}.txt",
        subj, cond_str
    ));
    let mut f1 = fs::File::create(&path1)?;
    writeln!(f1, "Subject\tSubject_number\tAge\tSex\tLettre_Presentee\tChiffre_Presentee\tREPONSE_LETTRE\tREPONSE_NUM1")?;
    for block in results.iter() {
        for trial in &block.trials {
            let letter_correct = if trial.expected_letter_match == trial.participant_pressed_letter {
                "1"
            } else {
                "0"
            };
            let num_correct = if trial.digit_correct { "1" } else { "0" };
            writeln!(
                f1,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                subj,
                subj_num,
                age,
                sex,
                trial.letter,
                trial.digit,
                letter_correct,
                num_correct
            )?;
        }
    }

    // 2. Performance file
    let path2 = base.join(format!(
        "Results_TloadDback_Performance/TloadDback_PERFORMANCE_TASK_{}{}.txt",
        subj, cond_str
    ));
    let mut f2 = fs::File::create(&path2)?;
    writeln!(f2, "Subject\tSubject_number\tAge\tSex\tPERFORMANCE")?;
    for block in results.iter() {
        writeln!(
            f2,
            "{}\t{}\t{}\t{}\t{:.10}",
            subj, subj_num, age, sex, block.performance
        )?;
    }

    // 3. Performance by type of answer
    let path3 = base.join(format!(
        "Results_TloadDback_Performance_Type_answer/TloadDback_PERF_by_TofR_TASK_{}{}.txt",
        subj, cond_str
    ));
    let mut f3 = fs::File::create(&path3)?;
    writeln!(
        f3,
        "Subject\tCorrect_answer\tCorrect_omission\tOmission\tFAs\tCorrect_answerNUM"
    )?;
    for block in results.iter() {
        let omission_rate = if block.answer_letter_type1 <= 1.0 {
            1.0 - block.answer_letter_type1
        } else {
            0.0
        };
        let fa_rate = if block.answer_letter_type2 <= 1.0 {
            1.0 - block.answer_letter_type2
        } else {
            0.0
        };
        writeln!(
            f3,
            "{}\t{:.10}\t{:.10}\t{:.10}\t{:.10}\t{:.10}",
            subj,
            block.answer_letter_type1,
            block.answer_letter_type2,
            omission_rate,
            fa_rate,
            block.answer_number_mean
        )?;
    }

    // 4. Reaction times
    let path4 = base.join(format!(
        "Results_TloadDback_Performance_RTs/TloadDback_RTs_TASK_{}{}.txt",
        subj, cond_str
    ));
    let mut f4 = fs::File::create(&path4)?;
    writeln!(
        f4,
        "Subject\tAnswer_Letter\tGiven_Letter\tRTs_Letter\tGiven_Num\tRTs_Num"
    )?;
    let std_val = *state.std_value.lock().map_err(|_| AppError::LockPoisoned)?;
    for block in results.iter() {
        for trial in &block.trials {
            let expected = if trial.expected_letter_match {
                "1"
            } else {
                "0"
            };
            let given_letter = if trial.participant_pressed_letter {
                "1"
            } else {
                "0"
            };
            let rt_letter = trial
                .letter_rt_ms
                .map(|rt| rt / (std_val * 1000.0))
                .unwrap_or(1.0);
            let given_num = if trial.digit_correct { "1" } else { "0" };
            let rt_num = trial
                .digit_rt_ms
                .map(|rt| rt / (std_val * 1000.0))
                .unwrap_or(1.0);
            writeln!(
                f4,
                "{}\t{}\t{}\t{:.10}\t{}\t{:.10}",
                subj, expected, given_letter, rt_letter, given_num, rt_num
            )?;
        }
    }

    // 5. Begin/End time
    let path5 = base.join(format!(
        "Results_TloadDback_Performance_Time/BEGXP_ENDXP_{}{}.txt",
        subj, cond_str
    ));
    let mut f5 = fs::File::create(&path5)?;
    writeln!(f5, "Subject\tTime_Hour")?;
    writeln!(f5, "{}\t{}\t{}", subj, begin_time, end_time)?;

    *state.phase.lock().map_err(|_| AppError::LockPoisoned)? = Phase::ExperimentComplete;

    Ok(base.to_string_lossy().to_string())
}

/// Save pretest results
#[tauri::command]
pub fn save_pretest_results(state: State<'_, AppState>, hcl: f64) -> Result<String> {
    let participant = state
        .participant
        .lock()
        .map_err(|_| AppError::LockPoisoned)?;
    let participant = participant
        .as_ref()
        .ok_or_else(|| AppError::Custom("No participant set".into()))?;

    let output_dir = state
        .output_dir
        .lock()
        .map_err(|_| AppError::LockPoisoned)?;

    let base = std::path::Path::new(&*output_dir);
    fs::create_dir_all(base.join("Results_TloadDback_PRETEST"))?;

    let path = base.join(format!(
        "Results_TloadDback_PRETEST/PRETEST_{}.txt",
        participant.name
    ));
    let mut f = fs::File::create(&path)?;
    writeln!(f, "Subject\tSubject_number\tAge\tSex\tPRETEST_HCL")?;
    writeln!(
        f,
        "{}\t{}\t{}\t{}\t{:.10}",
        participant.name, participant.number, participant.age, participant.sex, hcl
    )?;

    Ok(path.to_string_lossy().to_string())
}

/// Reset state for a new run
#[tauri::command]
pub fn reset_state(state: State<'_, AppState>) -> Result<()> {
    *state.participant.lock().map_err(|_| AppError::LockPoisoned)? = None;
    *state.phase.lock().map_err(|_| AppError::LockPoisoned)? = Phase::ParticipantInput;
    *state.pretest_hcl.lock().map_err(|_| AppError::LockPoisoned)? = None;
    *state
        .experiment_results
        .lock()
        .map_err(|_| AppError::LockPoisoned)? = Vec::new();
    *state.condition.lock().map_err(|_| AppError::LockPoisoned)? = None;
    *state.std_value.lock().map_err(|_| AppError::LockPoisoned)? = 1.4;
    Ok(())
}
