import { describe, expect, it } from "vitest";
import { PRESENCE_META } from "../src/components/PresenceBadge";

describe("LiAura Design System", () => {
  it("defines all presence statuses in Portuguese", () => {
    expect(PRESENCE_META.online.label).toBe("Online");
    expect(PRESENCE_META.busy.label).toBe("Ocupado");
    expect(PRESENCE_META.away.label).toBe("Ausente");
    expect(PRESENCE_META.invisible.label).toBe("Invisível");
    expect(PRESENCE_META.offline.label).toBe("Offline");
  });
});
