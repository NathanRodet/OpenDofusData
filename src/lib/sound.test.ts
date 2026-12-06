import { describe, expect, it, vi } from "vitest";
import { canPlay, MIN_GAP_MS, playPercepteurSound } from "./sound";

describe("percepteur sound", () => {
  it("plays the first time", () => {
    expect(canPlay(1000, Number.NEGATIVE_INFINITY)).toBe(true);
  });

  it("ignores a second signal in the same burst", () => {
    expect(canPlay(1000 + MIN_GAP_MS - 1, 1000)).toBe(false);
  });

  it("plays again once the gap has passed", () => {
    expect(canPlay(1000 + MIN_GAP_MS, 1000)).toBe(true);
  });
});

describe("playing the sound", () => {
  it("plans the notes only after the audio has resumed, never on a frozen clock", async () => {
    const events: string[] = [];
    class FakeAudio {
      currentTime = 0;
      destination = {};
      resume() {
        events.push("resume");
        this.currentTime = 5;
        return Promise.resolve();
      }
      createGain() {
        const param = { setValueAtTime: () => undefined, exponentialRampToValueAtTime: () => undefined };
        const node = { gain: param, connect: (next: unknown) => next };
        return node;
      }
      createOscillator() {
        return {
          frequency: { value: 0 },
          connect: (next: unknown) => next,
          start: (at: number) => events.push(`start@${at}`),
          stop: () => undefined,
        };
      }
    }
    vi.stubGlobal("AudioContext", FakeAudio);
    await playPercepteurSound(1_000_000);
    expect(events[0]).toBe("resume");
    expect(events.slice(1)).toEqual(["start@5", "start@5.14"]);
    vi.unstubAllGlobals();
  });
});
