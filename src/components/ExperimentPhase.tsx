import { useState, useEffect, useRef } from "react";
import PauseScreen from "./PauseScreen";
import StimulusRunner from "./StimulusRunner";
import {
  getRandomSeries,
  getRandomDigits,
  getStdValue,
  getRepetitions,
  submitExperimentBlock,
  saveExperimentResults,
} from "../ipc";
import type { Phase, TrialSubmission } from "../types";

interface Props {
  onPhaseChange: (phase: Phase) => void;
}

export default function ExperimentPhase({ onPhaseChange }: Props) {
  const [stdSeconds, setStdSeconds] = useState(1.0);
  const [totalReps, setTotalReps] = useState(0);
  const [currentRep, setCurrentRep] = useState(0);
  const [trialConfigs, setTrialConfigs] = useState<
    { letter: string; expectedMatch: boolean; digit: string }[]
  >([]);
  const [loading, setLoading] = useState(true);
  const [showPause, setShowPause] = useState(false);
  const [runKey, setRunKey] = useState(0);
  const beginTimeRef = useRef("");

  useEffect(() => {
    const init = async () => {
      const std = await getStdValue();
      const reps = await getRepetitions();
      setStdSeconds(std);
      setTotalReps(reps);
      beginTimeRef.current = new Date().toLocaleString();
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
    await submitExperimentBlock(block);

    const nextRep = currentRep + 1;
    setCurrentRep(nextRep);

    if (nextRep >= totalReps) {
      // Experiment complete
      const endTime = new Date().toLocaleString();
      await saveExperimentResults(beginTimeRef.current, endTime);
      onPhaseChange("experimentComplete");
    } else {
      // Show pause between blocks
      setShowPause(true);
    }
  };

  const handlePauseContinue = async () => {
    setShowPause(false);
    await loadBlock();
    setRunKey((k) => k + 1);
  };

  if (showPause) {
    return (
      <PauseScreen
        message={`PAUSE: Block ${currentRep}/${totalReps} complete. Take a break.`}
        onContinue={handlePauseContinue}
      />
    );
  }

  if (loading || trialConfigs.length === 0) {
    return (
      <div className="screen">
        <div className="instruction-text">
          Preparing block {currentRep + 1}/{totalReps || "..."}...
        </div>
      </div>
    );
  }

  return (
    <StimulusRunner
      key={`experiment-${runKey}`}
      stdSeconds={stdSeconds}
      trials={trialConfigs}
      onComplete={handleBlockComplete}
      collectResponses
    />
  );
}
