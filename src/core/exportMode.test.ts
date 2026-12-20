import { describe, expect, it } from "vitest";

import { exportModeFor, keyframeCopyReady } from "./exportMode";

describe("exportModeFor", () => {
  it("is frame-accurate only when wanted and supported", () => {
    const supported = { status: "supported" } as const;
    expect(exportModeFor(true, supported)).toBe("frameAccurate");
    expect(exportModeFor(false, supported)).toBe("keyframeCopy");
  });

  it("falls back to a keyframe copy for a file the backend cannot cut that way", () => {
    const unsupported = { status: "unsupported", reason: "not H.264" } as const;
    expect(exportModeFor(true, unsupported)).toBe("keyframeCopy");
  });
});

describe("keyframeCopyReady", () => {
  it("requires a completed scan with at least one keyframe", () => {
    expect(keyframeCopyReady(false, null, 1)).toBe(true);
    expect(keyframeCopyReady(true, null, 1)).toBe(false);
    expect(keyframeCopyReady(false, "ffprobe failed", 1)).toBe(false);
    expect(keyframeCopyReady(false, null, 0)).toBe(false);
  });
});
