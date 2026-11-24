import { describe, expect, it } from "vitest";
import { getWindowParam } from "../src/services/tauriBridge";

describe("tauriBridge helpers", () => {
  it("extracts window label from query string", () => {
    expect(getWindowParam("?window=chat-prova_tecnica")).toBe("chat-prova_tecnica");
    expect(getWindowParam("")).toBeNull();
  });
});
