import React from "react";
import { useAnyKey } from "../hooks/useKeyPress";

interface Props {
  title: string;
  lines: string[];
  onContinue: () => void;
}

export default function InstructionScreen({ title, lines, onContinue }: Props) {
  useAnyKey(onContinue);

  return (
    <div className="screen">
      <div className="instruction-title">{title}</div>
      {lines.map((line, i) => (
        <div key={i} className="instruction-text" style={{ marginBottom: 12 }}>
          {line}
        </div>
      ))}
      <div className="instruction-continue">Press any key to continue</div>
    </div>
  );
}
