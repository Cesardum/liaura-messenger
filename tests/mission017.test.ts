import { describe, expect, it } from "vitest";
import { LIAURA_EMOTICONS, parseEmoticonSegments } from "../src/services/emoticons";
import { shouldPlaySound } from "../src/services/soundEngine";

describe("Mission 017 — Emoticons e Áudio", () => {
  it("provides 16 LiAura emoticons and parses shortcuts", () => {
    expect(LIAURA_EMOTICONS.length).toBe(16);
    const segments = parseEmoticonSegments("Olá :) (crown)");
    expect(segments.some((s) => s.type === "emoticon" && s.value.code === ":)")).toBe(true);
    expect(segments.some((s) => s.type === "emoticon" && s.value.code === "(crown)")).toBe(true);
  });

  it("mutes sounds when user status is busy or muted", () => {
    expect(shouldPlaySound("busy", false)).toBe(false);
    expect(shouldPlaySound("online", true)).toBe(false);
    expect(shouldPlaySound("online", false)).toBe(true);
  });
});
