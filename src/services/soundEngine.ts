export type SoundEventKind = "contact_online" | "new_message" | "transfer_done" | "nudge";

export function shouldPlaySound(status: string, muted: boolean): boolean {
  if (muted) return false;
  return status.trim().toLowerCase() !== "busy";
}

const FREQUENCIES: Record<SoundEventKind, number[]> = {
  contact_online: [523.25, 659.25],
  new_message: [587.33, 880],
  transfer_done: [659.25, 783.99, 1046.5],
  nudge: [330, 440, 330],
};

export function playLiAuraSound(kind: SoundEventKind, status: string, muted: boolean): void {
  if (!shouldPlaySound(status, muted) || typeof window === "undefined") return;
  const AudioCtx = window.AudioContext;
  if (!AudioCtx) return;

  const ctx = new AudioCtx();
  const notes = FREQUENCIES[kind];
  notes.forEach((freq, idx) => {
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = "sine";
    osc.frequency.value = freq;
    gain.gain.setValueAtTime(0.06, ctx.currentTime + idx * 0.08);
    gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + idx * 0.08 + 0.14);
    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start(ctx.currentTime + idx * 0.08);
    osc.stop(ctx.currentTime + idx * 0.08 + 0.15);
  });
}
