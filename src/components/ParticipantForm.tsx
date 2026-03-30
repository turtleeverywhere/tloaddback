import React, { useState } from "react";

interface Props {
  /** If true, also shows condition + STD fields for main experiment */
  experimentMode?: boolean;
  onSubmit: (data: {
    name: string;
    number: string;
    age: string;
    sex: string;
    condition?: string;
    stdValue?: number;
  }) => void;
}

export default function ParticipantForm({ experimentMode, onSubmit }: Props) {
  const [name, setName] = useState("");
  const [number, setNumber] = useState("");
  const [age, setAge] = useState("");
  const [sex, setSex] = useState("1");
  const [condition, setCondition] = useState("HCL");
  const [stdValue, setStdValue] = useState("1.0");

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!name || !number || !age) return;

    onSubmit({
      name,
      number,
      age,
      sex,
      ...(experimentMode
        ? { condition, stdValue: parseFloat(stdValue) }
        : {}),
    });
  };

  return (
    <div className="screen">
      <div className="instruction-title">
        {experimentMode ? "Main Experiment Setup" : "Training & Pretest"}
      </div>
      <form className="form-container" onSubmit={handleSubmit}>
        <label>
          Participant Name/Code
          <input
            value={name}
            onChange={(e) => setName(e.target.value)}
            autoFocus
          />
        </label>
        <label>
          Participant Number
          <input value={number} onChange={(e) => setNumber(e.target.value)} />
        </label>
        <label>
          Age
          <input value={age} onChange={(e) => setAge(e.target.value)} />
        </label>
        <label>
          Sex
          <select value={sex} onChange={(e) => setSex(e.target.value)}>
            <option value="1">Men</option>
            <option value="2">Women</option>
          </select>
        </label>

        {experimentMode && (
          <>
            <label>
              Condition
              <select
                value={condition}
                onChange={(e) => setCondition(e.target.value)}
              >
                <option value="HCL">HCL (High Cognitive Load)</option>
                <option value="LCL">LCL (Low Cognitive Load)</option>
              </select>
            </label>
            <label>
              STD Value (seconds)
              <input
                type="number"
                step="0.1"
                min="0.3"
                max="2.0"
                value={stdValue}
                onChange={(e) => setStdValue(e.target.value)}
              />
            </label>
          </>
        )}

        <button type="submit">Start</button>
      </form>
    </div>
  );
}
