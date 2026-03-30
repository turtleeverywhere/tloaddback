import { invoke } from "@tauri-apps/api/core";
import type {
  SeriesData,
  DigitTrainingData,
  LetterTrainingData,
  BlockSubmission,
  PerformanceResult,
  PretestResult,
  Phase,
} from "./types";

export async function setParticipant(
  name: string,
  number: string,
  age: string,
  sex: string,
): Promise<void> {
  return invoke("set_participant", { name, number, age, sex });
}

export async function setExperimentParams(
  name: string,
  number: string,
  age: string,
  sex: string,
  condition: string,
  stdValue: number,
): Promise<void> {
  return invoke("set_experiment_params", {
    name,
    number,
    age,
    sex,
    condition,
    stdValue,
  });
}

export async function getPhase(): Promise<Phase> {
  return invoke("get_phase");
}

export async function advancePhase(): Promise<Phase> {
  return invoke("advance_phase");
}

export async function getDigitTraining(round: number): Promise<DigitTrainingData> {
  return invoke("get_digit_training", { round });
}

export async function getLetterTraining(round: number): Promise<LetterTrainingData> {
  return invoke("get_letter_training", { round });
}

export async function getRandomSeries(): Promise<SeriesData> {
  return invoke("get_random_series");
}

export async function getRandomDigits(count: number): Promise<string[]> {
  return invoke("get_random_digits", { count });
}

export async function getStdValue(): Promise<number> {
  return invoke("get_std_value");
}

export async function setStdValue(value: number): Promise<void> {
  return invoke("set_std_value", { value });
}

export async function getRepetitions(): Promise<number> {
  return invoke("get_repetitions");
}

export async function submitLearningBlock(
  block: BlockSubmission,
): Promise<PerformanceResult> {
  return invoke("submit_learning_block", { block });
}

export async function submitPretestBlock(
  block: BlockSubmission,
  consecutiveErrors: number,
  accumulatedErrors: number,
): Promise<PretestResult> {
  return invoke("submit_pretest_block", {
    block,
    consecutiveErrors,
    accumulatedErrors,
  });
}

export async function submitExperimentBlock(
  block: BlockSubmission,
): Promise<PerformanceResult> {
  return invoke("submit_experiment_block", { block });
}

export async function saveExperimentResults(
  beginTime: string,
  endTime: string,
): Promise<string> {
  return invoke("save_experiment_results", { beginTime, endTime });
}

export async function savePretestResults(hcl: number): Promise<string> {
  return invoke("save_pretest_results", { hcl });
}

export async function resetState(): Promise<void> {
  return invoke("reset_state");
}
