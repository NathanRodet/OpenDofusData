import { describe, expect, it } from "vitest";
import { canPlay, MIN_GAP_MS } from "./sound";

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
