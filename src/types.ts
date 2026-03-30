export interface SeriesData {
  letters: string[];
  responses: boolean[];
}

export interface DigitTrainingData {
  digits: string[];
}

export interface LetterTrainingData {
  letters: string[];
}

export interface TrialSubmission {
  letter: string;
  digit: string;
  expectedLetterMatch: boolean;
  participantPressedLetter: boolean;
  digitResponse: string | null;
  letterRtMs: number | null;
  digitRtMs: number | null;
}

export interface BlockSubmission {
  seriesIndex: number;
  trials: TrialSubmission[];
}

export interface PerformanceResult {
  performance: number;
  answerLetter: number;
  answerLetterType1: number;
  answerLetterType2: number;
  answerNumberMean: number;
  passed: boolean;
}

export interface PretestResult {
  performance: number;
  passed: boolean;
  consecutiveErrors: number;
  accumulatedErrors: number;
  currentStd: number;
  pretestComplete: boolean;
  pretestHcl: number | null;
}

export type Phase =
  | "participantInput"
  | "generalInstructions"
  | { digitTraining: { round: number } }
  | "digitTrainingPause"
  | "letterInstructions"
  | { letterTraining: { round: number } }
  | "letterTrainingPause"
  | "combinedInstructions"
  | "learningLoop"
  | "pretestTransition"
  | "pretest"
  | { pretestComplete: { hcl: number } }
  | "experimentInput"
  | "experimentInstructions"
  | "experiment"
  | "experimentComplete";
