import { useEffect } from "react";
import { backend } from "../lib/backend";
import { playPercepteurSound } from "../lib/sound";

/** Plays the sound for each alert the backend raises. The backend raises none unless the player turned the option on. */
export function usePercepteurSound(): void {
  useEffect(
    () =>
      backend.onLog((entry) => {
        if (entry.alert) void playPercepteurSound();
      }),
    [],
  );
}
