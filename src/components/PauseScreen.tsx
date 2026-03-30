import React from "react";
import { useAnyKey } from "../hooks/useKeyPress";

interface Props {
  message: string;
  onContinue: () => void;
}

export default function PauseScreen({ message, onContinue }: Props) {
  useAnyKey(onContinue);

  return (
    <div className="screen">
      <div className="pause-text">{message}</div>
      <div className="pause-continue">Press any key to continue</div>
    </div>
  );
}
