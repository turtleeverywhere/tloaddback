import React, { useState, useEffect, useCallback } from "react";
import InstructionScreen from "./InstructionScreen";
import PauseScreen from "./PauseScreen";
import StimulusRunner from "./StimulusRunner";
import {
  getDigitTraining,
  getLetterTraining,
  getRandomSeries,
  getRandomDigits,
  getStdValue,
  setStdValue,
  submitLearningBlock,
  advancePhase,
} from "../ipc";
import type { Phase, TrialSubmission } from "../types";

interface Props {
  phase: Phase;
  onPhaseChange: (phase: Phase) => void;
}

/** Generates digit-only trial configs */
function makeDigitTrials(digits: string[]) {
  return digits.map((d) => ({
    letter: "",
    expectedMatch: false,
    digit: d,
  }));
}

/** Generates letter training trial configs (letters shown, digits hidden/black) */
function makeLetterTrials(letters: string[], digits: string[]) {
  return letters.map((l, i) => ({
    letter: l,
    expectedMatch: i > 0 && l === letters[i - 1],
    digit: digits[i] || "0",
  }));
}

/** Generates combined trial configs from series data */
function makeCombinedTrials(
  letters: string[],
  responses: boolean[],
  digits: string[],
) {
  return letters.map((l, i) => ({
    letter: l,
    expectedMatch: responses[i],
    digit: digits[i] || "0",
  }));
}

export default function TrainingPhase({ phase, onPhaseChange }: Props) {
  const [trialConfigs, setTrialConfigs] = useState<
    { letter: string; expectedMatch: boolean; digit: string }[]
  >([]);
  const [stdSeconds, setStdSeconds] = useState(1.5);
  const [loading, setLoading] = useState(false);
  const [learningAttempts, setLearningAttempts] = useState(0);
  const [lastPerformance, setLastPerformance] = useState<number | null>(null);
  const [runKey, setRunKey] = useState(0);

  // Load STD on mount
  useEffect(() => {
    getStdValue().then(setStdSeconds).catch(console.error);
  }, []);

  const phaseStr =
    typeof phase === "string"
      ? phase
      : Object.keys(phase as Record<string, unknown>)[0];

  // Load trial data when entering a stimulus phase
  useEffect(() => {
    const loadData = async () => {
      setLoading(true);
      try {
        if (phaseStr === "digitTraining") {
          const phaseObj = phase as { digitTraining: { round: number } };
          const data = await getDigitTraining(phaseObj.digitTraining.round);
          const trials = makeDigitTrials(data.digits);
          setTrialConfigs(trials);
          setStdSeconds(1.5); // Digit training uses 1.5s
        } else if (phaseStr === "letterTraining") {
          const phaseObj = phase as { letterTraining: { round: number } };
          const data = await getLetterTraining(phaseObj.letterTraining.round);
          const digits = await getRandomDigits(data.letters.length);
          const trials = makeLetterTrials(data.letters, digits);
          setTrialConfigs(trials);
          setStdSeconds(1.5); // Letter training uses 1.5s
        } else if (phaseStr === "learningLoop") {
          await loadLearningBlock();
        }
      } catch (e) {
        console.error("Failed to load trial data:", e);
      }
      setLoading(false);
    };
    loadData();
  }, [phase, runKey]);

  const loadLearningBlock = async () => {
    const series = await getRandomSeries();
    const digits = await getRandomDigits(30);
    const std = await getStdValue();
    setStdSeconds(std);
    setTrialConfigs(
      makeCombinedTrials(series.letters, series.responses, digits),
    );
  };

  const handleAdvance = async () => {
    const next = await advancePhase();
    onPhaseChange(next);
  };

  const handleDigitComplete = async (_results: TrialSubmission[]) => {
    // Digit training is observation-only, just advance
    await handleAdvance();
  };

  const handleLetterComplete = async (_results: TrialSubmission[]) => {
    await handleAdvance();
  };

  const handleLearningComplete = async (results: TrialSubmission[]) => {
    const block = {
      seriesIndex: 0,
      trials: results,
    };
    const perf = await submitLearningBlock(block);
    setLastPerformance(perf.performance);
    setLearningAttempts((a) => a + 1);

    if (perf.passed) {
      // Advance to pretest transition
      onPhaseChange("pretestTransition");
    }
    // If not passed, show pause then repeat
  };

  // Instruction screens
  if (phaseStr === "generalInstructions") {
    return (
      <InstructionScreen
        title="WELCOME"
        lines={[
          "In this task, you will see letters and numbers appearing on the screen one by one.",
          "",
          "1. LETTERS: Press SPACE when the current letter is the same as the previous one.",
          "2. NUMBERS: Press 2 for even numbers, press 3 for odd numbers.",
        ]}
        onContinue={handleAdvance}
      />
    );
  }

  if (phaseStr === "digitTrainingPause") {
    return (
      <PauseScreen
        message="LET'S REPEAT IT!"
        onContinue={handleAdvance}
      />
    );
  }

  if (phaseStr === "letterInstructions") {
    return (
      <InstructionScreen
        title="WELL DONE! Let's go now with the letters"
        lines={[
          "Practice with letters only.",
          "Press SPACE when the current letter matches the PREVIOUS letter.",
        ]}
        onContinue={handleAdvance}
      />
    );
  }

  if (phaseStr === "letterTrainingPause") {
    return (
      <PauseScreen
        message="LET'S REPEAT IT!"
        onContinue={handleAdvance}
      />
    );
  }

  if (phaseStr === "combinedInstructions") {
    return (
      <InstructionScreen
        title="WELL DONE! Let's go now with letters and digits at the same time"
        lines={[
          "Both tasks together: respond to letters AND digits.",
          "Press SPACE for repeated letters. Press 2/3 for even/odd digits.",
        ]}
        onContinue={handleAdvance}
      />
    );
  }

  // Digit training
  if (phaseStr === "digitTraining" && trialConfigs.length > 0 && !loading) {
    return (
      <StimulusRunner
        key={`digit-${runKey}-${JSON.stringify(phase)}`}
        stdSeconds={stdSeconds}
        trials={trialConfigs}
        onComplete={handleDigitComplete}
        collectResponses={false}
        digitsOnly
      />
    );
  }

  // Letter training
  if (phaseStr === "letterTraining" && trialConfigs.length > 0 && !loading) {
    return (
      <StimulusRunner
        key={`letter-${runKey}-${JSON.stringify(phase)}`}
        stdSeconds={stdSeconds}
        trials={trialConfigs}
        onComplete={handleLetterComplete}
        collectResponses={true}
        lettersOnly
      />
    );
  }

  // Learning loop
  if (phaseStr === "learningLoop") {
    // If last attempt failed, show pause first
    if (lastPerformance !== null && lastPerformance <= 0.85) {
      return (
        <PauseScreen
          message={`PAUSE: Let's take a break. (Performance: ${(lastPerformance * 100).toFixed(1)}%)`}
          onContinue={() => {
            setLastPerformance(null);
            setRunKey((k) => k + 1);
          }}
        />
      );
    }

    if (trialConfigs.length > 0 && !loading) {
      return (
        <StimulusRunner
          key={`learning-${runKey}`}
          stdSeconds={stdSeconds}
          trials={trialConfigs}
          onComplete={handleLearningComplete}
          collectResponses
        />
      );
    }
  }

  // Loading state
  return (
    <div className="screen">
      <div className="instruction-text">Loading...</div>
    </div>
  );
}
