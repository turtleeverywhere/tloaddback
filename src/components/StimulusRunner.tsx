import React, { useState, useEffect, useRef, useCallback } from "react";
import type { TrialSubmission } from "../types";

interface TrialConfig {
  letter: string;
  expectedMatch: boolean;
  digit: string;
}

interface Props {
  /** Stimulus Time Duration in seconds */
  stdSeconds: number;
  /** Array of 30 trials */
  trials: TrialConfig[];
  /** Called when all 30 trials are complete */
  onComplete: (results: TrialSubmission[]) => void;
  /** Whether to collect responses (false for observation-only digit training) */
  collectResponses?: boolean;
  /** If true, only show letters (no digits) — for letter training */
  lettersOnly?: boolean;
  /** If true, only show digits (no letters) — for digit training */
  digitsOnly?: boolean;
}

type StimulusPhase = "letter" | "digit" | "done";

/**
 * Core stimulus presentation engine.
 * Uses requestAnimationFrame + performance.now() for precise timing.
 * 
 * Each trial:
 * 1. Display letter for STD duration, capture key response
 * 2. Display digit for STD duration, capture key response
 * 
 * Timing is managed via performance.now() to avoid drift from setTimeout.
 */
export default function StimulusRunner({
  stdSeconds,
  trials,
  onComplete,
  collectResponses = true,
  lettersOnly = false,
  digitsOnly = false,
}: Props) {
  const stdMs = stdSeconds * 1000;

  const [trialIndex, setTrialIndex] = useState(0);
  const [phase, setPhase] = useState<StimulusPhase>(digitsOnly ? "digit" : "letter");
  const [currentStimulus, setCurrentStimulus] = useState("");

  const resultsRef = useRef<TrialSubmission[]>([]);
  const phaseStartRef = useRef<number>(0);
  const letterResponseRef = useRef<{ pressed: boolean; rtMs: number | null }>({
    pressed: false,
    rtMs: null,
  });
  const digitResponseRef = useRef<{ key: string | null; rtMs: number | null }>({
    key: null,
    rtMs: null,
  });
  const rafRef = useRef<number>(0);
  const completedRef = useRef(false);

  // Start first trial
  useEffect(() => {
    if (trials.length === 0) return;
    completedRef.current = false;
    resultsRef.current = [];
    startPhase(digitsOnly ? "digit" : "letter", 0);

    return () => {
      cancelAnimationFrame(rafRef.current);
    };
  }, []);

  const startPhase = useCallback(
    (newPhase: StimulusPhase, idx: number) => {
      if (idx >= trials.length || completedRef.current) {
        finishBlock();
        return;
      }

      const trial = trials[idx];
      setTrialIndex(idx);
      setPhase(newPhase);

      if (newPhase === "letter") {
        setCurrentStimulus(trial.letter);
        letterResponseRef.current = { pressed: false, rtMs: null };
        digitResponseRef.current = { key: null, rtMs: null };
      } else if (newPhase === "digit") {
        setCurrentStimulus(trial.digit);
      }

      phaseStartRef.current = performance.now();

      // Schedule phase end using rAF loop for precision
      const checkEnd = () => {
        const elapsed = performance.now() - phaseStartRef.current;
        if (elapsed >= stdMs) {
          onPhaseEnd(newPhase, idx);
        } else {
          rafRef.current = requestAnimationFrame(checkEnd);
        }
      };
      rafRef.current = requestAnimationFrame(checkEnd);
    },
    [trials, stdMs],
  );

  const onPhaseEnd = useCallback(
    (currentPhase: StimulusPhase, idx: number) => {
      if (currentPhase === "letter") {
        if (lettersOnly) {
          // Record result and move to next trial
          const trial = trials[idx];
          resultsRef.current.push({
            letter: trial.letter,
            digit: trial.digit,
            expectedLetterMatch: trial.expectedMatch,
            participantPressedLetter: letterResponseRef.current.pressed,
            digitResponse: null,
            letterRtMs: letterResponseRef.current.rtMs,
            digitRtMs: null,
          });
          startPhase("letter", idx + 1);
        } else {
          // Move to digit phase
          startPhase("digit", idx);
        }
      } else if (currentPhase === "digit") {
        if (digitsOnly) {
          // Digit-only mode: just move to next
          resultsRef.current.push({
            letter: "",
            digit: trials[idx].digit,
            expectedLetterMatch: false,
            participantPressedLetter: false,
            digitResponse: digitResponseRef.current.key,
            letterRtMs: null,
            digitRtMs: digitResponseRef.current.rtMs,
          });
          startPhase("digit", idx + 1);
        } else {
          // Record full trial result
          const trial = trials[idx];
          resultsRef.current.push({
            letter: trial.letter,
            digit: trial.digit,
            expectedLetterMatch: trial.expectedMatch,
            participantPressedLetter: letterResponseRef.current.pressed,
            digitResponse: digitResponseRef.current.key,
            letterRtMs: letterResponseRef.current.rtMs,
            digitRtMs: digitResponseRef.current.rtMs,
          });
          // Next trial
          startPhase("letter", idx + 1);
        }
      }
    },
    [trials, lettersOnly, digitsOnly, startPhase],
  );

  const finishBlock = useCallback(() => {
    if (completedRef.current) return;
    completedRef.current = true;
    cancelAnimationFrame(rafRef.current);
    setPhase("done");
    onComplete(resultsRef.current);
  }, [onComplete]);

  // Key handler
  useEffect(() => {
    if (!collectResponses) return;

    const handler = (e: KeyboardEvent) => {
      e.preventDefault();
      const now = performance.now();
      const rt = now - phaseStartRef.current;

      if (phase === "letter") {
        // Any key counts as a "press" for letter (space is canonical but MATLAB uses any)
        if (!letterResponseRef.current.pressed) {
          letterResponseRef.current = { pressed: true, rtMs: rt };
        }
      } else if (phase === "digit") {
        // Only record 2 or 3
        if (
          (e.key === "2" || e.key === "3") &&
          digitResponseRef.current.key === null
        ) {
          digitResponseRef.current = { key: e.key, rtMs: rt };
        }
      }
    };

    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [phase, collectResponses]);

  if (phase === "done") {
    return <div className="screen" />;
  }

  return (
    <div className="screen">
      <div className="stimulus">{currentStimulus}</div>
    </div>
  );
}
