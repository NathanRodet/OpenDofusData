/** The short sound played when the player enters a map where a tax collector stands. Made with the browser, no file. */

const NOTES_HZ = [880, 1320];
const NOTE_SECONDS = 0.14;
const VOLUME = 0.25;
/** A second signal this close to the previous one is ignored (a map entry can repeat in a burst). */
export const MIN_GAP_MS = 1500;

let context: AudioContext | null = null;
let lastPlayedAt = Number.NEGATIVE_INFINITY;

/** Whether a sound may play now, given the time of the last one. */
export function canPlay(now: number, last: number): boolean {
  return now - last >= MIN_GAP_MS;
}

/**
 * Plays two quick notes. Does nothing when the browser has no audio or refuses it.
 * The notes are scheduled once the audio has resumed: a suspended context has a frozen clock, and notes planned
 * on it would be in the past when it wakes up, so they would start and stop at once without a sound.
 */
export async function playPercepteurSound(now: number = Date.now()): Promise<void> {
  if (!canPlay(now, lastPlayedAt)) return;
  lastPlayedAt = now;
  try {
    context ??= new AudioContext();
    const audio = context;
    await audio.resume();
    NOTES_HZ.forEach((frequency, index) => playNote(audio, frequency, index * NOTE_SECONDS));
  } catch {
    // No audio device: the sound is only a convenience.
  }
}

function playNote(audio: AudioContext, frequency: number, delay: number): void {
  const start = audio.currentTime + delay;
  const oscillator = audio.createOscillator();
  const gain = audio.createGain();
  oscillator.frequency.value = frequency;
  gain.gain.setValueAtTime(VOLUME, start);
  gain.gain.exponentialRampToValueAtTime(0.001, start + NOTE_SECONDS);
  oscillator.connect(gain).connect(audio.destination);
  oscillator.start(start);
  oscillator.stop(start + NOTE_SECONDS);
}
