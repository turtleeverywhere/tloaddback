import React, { useState, useEffect, useCallback } from "react";
import PauseScreen from "./PauseScreen";
import StimulusRunner from "./StimulusRunner";
import { getRandomSeries, getRandomDigits, submitPretestBlock, setStdValue, savePretestResults } from "../ipc";
import type { Phase, TrialSubmission, PretestResult } from "../types";

interface Props {
  onPhaseChange: (phase: Phase) => void;
}

export default function PretestPhase({ onPhaseChange }: Props) {
  const [stdSeconds, setStdSecondsLocal] = useState(1.3);
  const [consecutiveErrors, setConsecutiveErrors] = useState(0);
  const [accumulatedErrors, setAccumulatedErrors] = useState(0);
  const [trialConfigs, setTrialConfigs] = useState<
    { letter: string; expectedMatch: boolean; digit: string }[]
  >([]);
  const [loading, setLoading] = useState(true);
  const [showPause, setShowPause] = useState(false);
  const [lastResult, setLastResult] = useState<PretestResult | null>(null);
  const [runKey, setRunKey] = useState(0);

  // Initialize pretest STD
  useEffect(() => {
    const init = async () => {
      await setStdValue(1.3);
      await loadBlock();
    };
    init();
  }, []);

  const loadBlock = async () => {
    setLoading(true);
    const series = await getRandomSeries();
    const digits = await getRandomDigits(30);
    setTrialConfigs(
      series.letters.map((l: string, i: number) => ({
        letter: l,
        expectedMatch: series.responses[i],
        digit: digits[i],
      })),
    );
    setLoading(false);
  };

  const handleBlockComplete = async (results: TrialSubmission[]) => {
    const block = { seriesIndex: 0, trials: results };
    const result = await submitPretestBlock(
      block,
      consecutiveErrors,
      accumulatedErrors,
    );

    setLastResult(result);
    setConsecutiveErrors(result.consecutiveErrors);
    setAccumulatedErrors(result.accumulatedErrors);
    setStdSecondsLocal(result.currentStd);

    if (result.pretestComplete && result.pretestHcl !== null) {
      // Save pretest results
      await savePretestResults(result.pretestHcl);
      onPhaseChange({ pretestComplete: { hcl: result.pretestHcl } });
    } else {
      // Show pause, then continue
      setShowPause(true);
    }
  };

  const handlePauseContinue = async () => {
    setShowPause(false);
    await loadBlock();
    setRunKey((k) => k + 1);
  };

  if (showPause) {
    const msg = lastResult?.passed
      ? `PAUSE: Great! STD decreased to ${stdSeconds.toFixed(1)}s`
      : `PAUSE: Let's try again at ${stdSeconds.toFixed(1)}s (Performance: ${((lastResult?.performance ?? 0) * 100).toFixed(1)}%)`;
    return <PauseScreen message={msg} onContinue={handlePauseContinue} />;
  }

  if (loading || trialConfigs.length === 0) {
    return (
      <div className="screen">
        <div className="instruction-text">Preparing pretest...</div>
      </div>
    );
  }

  return (
    <StimulusRunner
      key={`pretest-${runKey}`}
      stdSeconds={stdSeconds}
      trials={trialConfigs}
      onComplete={handleBlockComplete}
      collectResponses
    />
  );
}
