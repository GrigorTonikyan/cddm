import { describe, expect, it } from "bun:test";
import { assertToolError, executeTool, RPC_ERRORS } from "../helpers";

describe("MCP Tool: cddm_diff_scan", () => {
  it("should run differential scan between git refs in compact mode by default", async () => {
    const res = await executeTool("cddm_diff_scan", {
      base_ref: "HEAD",
      target_ref: "HEAD",
      directory: ".",
      min_tokens: 50,
    });

    expect(res).toBeDefined();
    expect(res.summary_mode).toBe(true);
    expect(res.scan_id).toBeDefined();
    expect(res.summary).toBeDefined();
    expect(Array.isArray(res.top_diff_clones)).toBe(true);
    expect(res.diff_clones).toBeUndefined();
    expect(res._meta).toBeDefined();
    expect(res._meta.detail).toBe("compact");
    expect(typeof res.duration_ms).toBe("number");
  });

  it("should return full diff_clones when detail='full'", async () => {
    const res = await executeTool("cddm_diff_scan", {
      base_ref: "HEAD",
      target_ref: "HEAD",
      directory: ".",
      min_tokens: 50,
      detail: "full",
    });

    expect(res).toBeDefined();
    expect(Array.isArray(res.diff_clones)).toBe(true);
    expect(res._meta.detail).toBe("full");
  });

  it("should support include_ignored toggle in differential scan", async () => {
    const res = await executeTool("cddm_diff_scan", {
      base_ref: "HEAD",
      target_ref: "HEAD",
      directory: ".",
      min_tokens: 50,
      include_ignored: true,
    });

    expect(res).toBeDefined();
    expect(res.scan_id).toBeDefined();
  }, 30000);

  it("should reject diff scan when base_ref is missing", async () => {
    await assertToolError("cddm_diff_scan", {}, RPC_ERRORS.INVALID_PARAMS);
  });
});
