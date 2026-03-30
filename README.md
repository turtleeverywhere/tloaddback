# TloadDback — Time Load Dual Back Task

A cognitive psychology experiment desktop application built with **Rust + Tauri v2 + React + TypeScript**.

## What is TloadDback?

TloadDback (Time Load Dual Back Task) is a cognitive load experiment where participants perform two tasks simultaneously:

1. **Letter task (1-back):** Letters flash on screen one at a time. Press SPACE when the current letter matches the previous one.
2. **Number task:** A digit flashes after each letter. Press **2** for even, **3** for odd. (Digit 5 is never shown.)

The "time load" twist: stimulus display time (STD) is individually calibrated in a Pretest phase. Shorter STD = higher cognitive load.

## Two-Phase Workflow

### Phase 1: Training + Pretest
- Digit training (observation only)
- Letter training (1-back practice)
- Combined training (loop until >85% accuracy)
- **Pretest:** STD starts at 1.3s, decreases by 0.1s on success. Stops after 3 consecutive errors or 5 accumulated errors.
- Outputs `PRETEST_HCL` — the calibrated STD value.

### Phase 2: Main Experiment
- Uses the calibrated STD from pretest
- `REPE = round(16 / STD)` repetitions
- Records responses, reaction times, and performance per block
- Saves 5 output files per participant

## Performance Calculation

```
ANSWER_LETTER_TYPE1 = hits / total_targets
ANSWER_LETTER_TYPE2 = correct_rejections / total_non_targets
ANSWER_LETTER = TYPE1 * 0.65 + TYPE2 * 0.35
PERFORMANCE = ANSWER_LETTER * 0.65 + mean(ANSWER_NUMBER) * 0.35
```

## Tech Stack

- **Backend:** Rust (Tauri v2 commands, file I/O, state management)
- **Frontend:** React + TypeScript (stimulus rendering, precise timing via `requestAnimationFrame` + `performance.now()`)
- **UI:** Fullscreen, black background, white text, no decorations

## Building

### Prerequisites

- Rust (via rustup)
- Node.js 18+
- System dependencies for Tauri:
  - **Linux:** `libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev`
  - **macOS:** Xcode Command Line Tools
  - **Windows:** Visual Studio Build Tools + WebView2

### Development

```bash
npm install
npm run tauri dev
```

### Production Build

```bash
npm run tauri build
```

### Building a macOS .dmg

A `.dmg` installer is the standard way to distribute a macOS desktop app.

#### Prerequisites

1. **macOS machine** — Tauri builds macOS apps on macOS only (no cross-compilation).
2. **Xcode Command Line Tools:**
   ```bash
   xcode-select --install
   ```
3. **Rust** (via rustup):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source ~/.cargo/env
   ```
4. **Node.js 18+** — install via [nodejs.org](https://nodejs.org) or `brew install node`
5. **npm dependencies:**
   ```bash
   npm install
   ```

#### Build

```bash
npm run tauri build
```

Tauri will automatically produce both an `.app` bundle and a `.dmg` installer. After the build completes, find them at:

```
src-tauri/target/release/bundle/macos/TloadDback.app
src-tauri/target/release/bundle/dmg/TloadDback_*.dmg
```

#### Install

Double-click the `.dmg` file, drag `TloadDback.app` to your Applications folder, and launch it from there.

#### Code Signing (optional, recommended)

Without signing, macOS Gatekeeper will warn users on first launch. To bypass for local/research use:
```bash
# Right-click the .app → Open → Open anyway
# Or via terminal:
xattr -dr com.apple.quarantine /Applications/TloadDback.app
```

For full distribution, enroll in the [Apple Developer Program](https://developer.apple.com/programs/) and add your credentials to `src-tauri/tauri.conf.json` under `bundle.macOS`.

#### First-launch note

macOS may block the app the first time because it's unsigned. Go to **System Settings → Privacy & Security** and click **"Open Anyway"** after attempting to launch.

## Output Files

Results are saved to `~/Documents/TloadDback_Results/`:

| File | Content |
|------|---------|
| `TloadDback_REPONSES_TASK_{Subject}{Cond}.txt` | Raw responses per trial |
| `TloadDback_PERFORMANCE_TASK_{Subject}{Cond}.txt` | Performance per block |
| `TloadDback_PERF_by_TofR_TASK_{Subject}{Cond}.txt` | Performance by response type |
| `TloadDback_RTs_TASK_{Subject}{Cond}.txt` | Reaction times |
| `BEGXP_ENDXP_{Subject}{Cond}.txt` | Session start/end timestamps |

## Reference

Based on the original MATLAB implementation by Borragán, Slama & Peigneux (2013).

## License

MIT
