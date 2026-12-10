import { describe, expect, it } from "vitest";
import { getRuntimeLabel, isStandalonePwa, isTauriRuntime } from "./platform";

describe("platform runtime detection", () => {
  it("reports non-Tauri web-browser outside desktop container", () => {
    expect(isTauriRuntime()).toBe(false);
    expect(isStandalonePwa()).toBe(false);
    expect(getRuntimeLabel()).toBe("web-browser");
  });
});

