import { useState, useCallback } from "react";
import ParticipantForm from "./components/ParticipantForm";
import InstructionScreen from "./components/InstructionScreen";
import TrainingPhase from "./components/TrainingPhase";
import PretestPhase from "./components/PretestPhase";
import ExperimentPhase from "./components/ExperimentPhase";
import { setParticipant, setExperimentParams, resetState } from "./ipc";
import type { Phase } from "./types";
import { useAnyKey } from "./hooks/useKeyPress";

/**
 * Main application — two-phase workflow:
 * Phase 1: Training + Pretest (calibrates STD)
 * Phase 2: Main Experiment (uses calibrated STD)
 */
export default function App() {
  const [phase, setPhase] = useState<Phase>("participantInput");
  const [pretestHcl, setPretestHcl] = useState<number | null>(null);

  const phaseStr =
    typeof phase === "string"
      ? phase
      : Object.keys(phase as Record<string, unknown>)[0];

  const handleParticipantSubmit = async (data: {
    name: string;
    number: string;
    age: string;
    sex: string;
  }) => {
    await setParticipant(data.name, data.number, data.age, data.sex);
    setPhase("generalInstructions");
  };

  const handleExperimentSubmit = async (data: {
    name: string;
    number: string;
    age: string;
    sex: string;
    condition?: string;
    stdValue?: number;
  }) => {
    await setExperimentParams(
      data.name,
      data.number,
      data.age,
      data.sex,
      data.condition || "HCL",
      data.stdValue || 1.0,
    );
    setPhase("experimentInstructions");
  };

  const handlePhaseChange = useCallback((newPhase: Phase) => {
    // Check if pretest complete
    if (
      typeof newPhase === "object" &&
      "pretestComplete" in (newPhase as Record<string, unknown>)
    ) {
      const pc = newPhase as { pretestComplete: { hcl: number } };
      setPretestHcl(pc.pretestComplete.hcl);
    }
    setPhase(newPhase);
  }, []);

  // Phase 1 input
  if (phaseStr === "participantInput") {
    return <ParticipantForm onSubmit={handleParticipantSubmit} />;
  }

  // Training phases (instructions, digit/letter training, learning loop)
  if (
    [
      "generalInstructions",
      "digitTraining",
      "digitTrainingPause",
      "letterInstructions",
      "letterTraining",
      "letterTrainingPause",
      "combinedInstructions",
      "learningLoop",
    ].includes(phaseStr)
  ) {
    return <TrainingPhase phase={phase} onPhaseChange={handlePhaseChange} />;
  }

  // Transition to pretest
  if (phaseStr === "pretestTransition") {
    return (
      <PretestTransitionScreen
        onContinue={() => setPhase("pretest")}
      />
    );
  }

  // Pretest
  if (phaseStr === "pretest") {
    return <PretestPhase onPhaseChange={handlePhaseChange} />;
  }

  // Pretest complete — show HCL and transition to experiment
  if (phaseStr === "pretestComplete") {
    const hcl =
      pretestHcl ??
      (phase as { pretestComplete: { hcl: number } }).pretestComplete.hcl;
    return (
      <PretestCompleteScreen
        hcl={hcl}
        onContinue={() => setPhase("experimentInput")}
      />
    );
  }

  // Experiment input
  if (phaseStr === "experimentInput") {
    return (
      <ParticipantForm experimentMode onSubmit={handleExperimentSubmit} />
    );
  }

  // Experiment instructions
  if (phaseStr === "experimentInstructions") {
    return (
      <InstructionScreen
        title="READY?"
        lines={[
          "The experiment is about to begin.",
          "Remember: Press SPACE for repeated letters, 2/3 for even/odd digits.",
        ]}
        onContinue={() => setPhase("experiment")}
      />
    );
  }

  // Main experiment
  if (phaseStr === "experiment") {
    return <ExperimentPhase onPhaseChange={handlePhaseChange} />;
  }

  // Experiment complete
  if (phaseStr === "experimentComplete") {
    return (
      <ExperimentCompleteScreen
        onRestart={async () => {
          await resetState();
          setPhase("participantInput");
          setPretestHcl(null);
        }}
      />
    );
  }

  return (
    <div className="screen">
      <div className="instruction-text">Unknown phase: {JSON.stringify(phase)}</div>
    </div>
  );
}

// --- Sub-screens ---

function PretestTransitionScreen({ onContinue }: { onContinue: () => void }) {
  const [step, setStep] = useState(0);

  useAnyKey(() => {
    if (step === 0) {
      setStep(1);
    } else {
      onContinue();
    }
  }, true);

  if (step === 0) {
    return (
      <div className="screen">
        <div className="instruction-title success-text">CONGRATULATIONS!</div>
        <div className="instruction-text">
          You are ready to start the Pretest
        </div>
        <div className="instruction-continue">
          Take a long break first. Press any key when ready.
        </div>
      </div>
    );
  }

  return (
    <div className="screen">
      <div className="instruction-title">PRETEST</div>
      <div className="instruction-text">Press any key to start</div>
    </div>
  );
}

function PretestCompleteScreen({
  hcl,
  onContinue,
}: {
  hcl: number;
  onContinue: () => void;
}) {
  useAnyKey(onContinue);

  return (
    <div className="screen">
      <div className="instruction-title success-text">CONGRATULATIONS!</div>
      <div className="instruction-text">THE PRETEST IS FINISHED</div>
      <div className="performance-display" style={{ marginTop: 40 }}>
        Calibrated STD (PRETEST_HCL): {hcl.toFixed(2)}s
      </div>
      <div className="instruction-continue">
        Press any key to proceed to the main experiment setup
      </div>
    </div>
  );
}

function ExperimentCompleteScreen({ onRestart }: { onRestart: () => void }) {
  useAnyKey(onRestart);

  return (
    <div className="screen">
      <div className="instruction-title">THE EXPERIMENT IS FINISHED</div>
      <div className="instruction-text">
        Results have been saved. Thank you for participating!
      </div>
      <div className="instruction-continue">
        Press any key to start a new session
      </div>
    </div>
  );
}
