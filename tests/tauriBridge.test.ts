import { describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { getWindowParam, quitApp } from "../src/services/tauriBridge";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("tauriBridge helpers", () => {
  it("requests app exit through the native bridge, not window close", async () => {
    await quitApp();
    expect(invoke).toHaveBeenCalledExactlyOnceWith("quit_app");
  });

  it("extracts window label from query string", () => {
    expect(getWindowParam("?window=chat-prova_tecnica")).toBe("chat-prova_tecnica");
    expect(getWindowParam("")).toBeNull();
  });
});
