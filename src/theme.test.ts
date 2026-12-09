import { describe, expect, it } from "vitest";
import { inferSchoolLevelFromGrade, LEVEL_THEMES } from "./theme";

describe("Adaptive K-12 theme mapping", () => {
  it("maps grades 1-12 accurately to cap1, cap2, cap3", () => {
    expect(inferSchoolLevelFromGrade(1).schoolLevel).toBe("cap1");
    expect(inferSchoolLevelFromGrade(5).schoolLevel).toBe("cap1");
    expect(inferSchoolLevelFromGrade(6).schoolLevel).toBe("cap2");
    expect(inferSchoolLevelFromGrade(9).schoolLevel).toBe("cap2");
    expect(inferSchoolLevelFromGrade(10).schoolLevel).toBe("cap3");
    expect(inferSchoolLevelFromGrade(12).schoolLevel).toBe("cap3");
  });

  it("assigns slower default speech rate for primary school", () => {
    expect(LEVEL_THEMES.cap1.defaultSpeechRate).toBeLessThan(
      LEVEL_THEMES.cap3.defaultSpeechRate
    );
  });
});

