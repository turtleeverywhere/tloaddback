mod commands;
mod error;
mod series;
mod state;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::set_participant,
            commands::set_experiment_params,
            commands::get_phase,
            commands::advance_phase,
            commands::get_digit_training,
            commands::get_letter_training,
            commands::get_random_series,
            commands::get_random_digit,
            commands::get_random_digits,
            commands::get_std_value,
            commands::set_std_value,
            commands::get_repetitions,
            commands::submit_learning_block,
            commands::submit_pretest_block,
            commands::submit_experiment_block,
            commands::save_experiment_results,
            commands::save_pretest_results,
            commands::reset_state,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
