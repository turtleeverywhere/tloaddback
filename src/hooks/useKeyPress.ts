import { useEffect, useRef, useCallback } from "react";

/**
 * Hook that fires once per keydown, tracking the first key pressed
 * during a time window. Uses performance.now() for precise timing.
 */
export function useKeyPress(
  onKey: (key: string, timestampMs: number) => void,
  enabled: boolean = true,
) {
  const callbackRef = useRef(onKey);
  callbackRef.current = onKey;

  useEffect(() => {
    if (!enabled) return;

    const handler = (e: KeyboardEvent) => {
      e.preventDefault();
      callbackRef.current(e.key, performance.now());
    };

    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [enabled]);
}

/**
 * Hook for "press any key to continue" screens.
 */
export function useAnyKey(onPress: () => void, enabled: boolean = true) {
  const callbackRef = useRef(onPress);
  callbackRef.current = onPress;
  const firedRef = useRef(false);

  useEffect(() => {
    firedRef.current = false;
  }, [enabled]);

  useEffect(() => {
    if (!enabled) return;

    const handler = (e: KeyboardEvent) => {
      e.preventDefault();
      if (!firedRef.current) {
        firedRef.current = true;
        callbackRef.current();
      }
    };

    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [enabled]);
}
