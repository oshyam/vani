import { describe, expect, it } from "vitest";
import { z } from "zod";

const shortcut = z.string().min(1);

describe("settings validation", () => {
  it("rejects an empty shortcut", () => {
    expect(shortcut.safeParse("").success).toBe(false);
    expect(shortcut.safeParse("CommandOrControl+Shift+Space").success).toBe(true);
  });
});
