import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "bun:test";
import { executeTool } from "../helpers";

describe("MCP Tool: cddm_detect_dead_code", () => {
  it("should run polyglot dead code detection in compact mode by default", async () => {
    const res = await executeTool("cddm_detect_dead_code", {
      directory: "crates/cddm-lsp",
      min_tokens: 50,
      static_only: true,
    });

    expect(res).toBeDefined();
    expect(res.summary_mode).toBe(true);
    expect(res._meta).toBeDefined();
    expect(res._meta.detail).toBe("compact");
    expect(typeof res.total_dead_items).toBe("number");
    expect(typeof res.dead_functions).toBe("number");
    expect(typeof res.unreachable_blocks).toBe("number");
    expect(typeof res.dead_clones).toBe("number");
    expect(typeof res.total_dead_lines).toBe("number");
    expect(typeof res.estimated_savings_pct).toBe("number");
    expect(Array.isArray(res.top_items)).toBe(true);
    expect(res.items).toBeUndefined();
  }, 30000);

  it("should support running with default parameters and explicit detail='full'", async () => {
    const res = await executeTool("cddm_detect_dead_code", {
      directory: "crates/cddm-lsp",
      detail: "full",
    });

    expect(res).toBeDefined();
    expect(typeof res.total_dead_items).toBe("number");
    expect(Array.isArray(res.items)).toBe(true);
    expect(res._meta.detail).toBe("full");
  }, 30000);

  it("should not classify closing braces as unreachable statement dead code (Gitea Issue #144)", async () => {
    const tmpDir = join(import.meta.dir, "../fixtures/tmp-issue-144-" + Date.now());
    mkdirSync(tmpDir, { recursive: true });
    try {
      const code = `function resolvePath(dir: string, file: string): string | null {
  const list = [dir, file];
  for (const item of list) {
    if (item.length > 0) {
      return item;
    }
  }
  return null;
}
`;
      await Bun.write(join(tmpDir, "sample.ts"), code);
      const res = await executeTool("cddm_detect_dead_code", {
        directory: tmpDir,
        min_tokens: 1,
        static_only: true,
        detail: "full",
      });

      expect(res).toBeDefined();
      const unreachable = (res.items as Array<{ kind: string }>).filter(
        (i) => i.kind === "unreachable_block",
      );
      expect(unreachable.length).toBe(0);
    } finally {
      rmSync(tmpDir, { recursive: true, force: true });
    }
  }, 30000);

  it("should return compact dead code summary when summary_only is true", async () => {
    const res = await executeTool("cddm_detect_dead_code", {
      directory: "crates/cddm-lsp",
      min_tokens: 50,
      static_only: true,
      summary_only: true,
    });

    expect(res).toBeDefined();
    expect(res.summary_mode).toBe(true);
    expect(typeof res.total_dead_items).toBe("number");
    expect(Array.isArray(res.top_items)).toBe(true);
    expect(res.items).toBeUndefined();
  }, 30000);

  it("should support include_ignored toggle in dead code detection", async () => {
    const res = await executeTool("cddm_detect_dead_code", {
      directory: "crates/cddm-lsp",
      min_tokens: 50,
      static_only: true,
      include_ignored: true,
    });

    expect(res).toBeDefined();
    expect(typeof res.total_dead_items).toBe("number");
  }, 30000);

  it("should evaluate fail_on_findings gate and omit gate when unrequested", async () => {
    const tmpDir = mkdtempSync(join(tmpdir(), "cddm-mcp-dc-gate-"));
    try {
      await Bun.write(
        join(tmpDir, "dead.ts"),
        [
          "function usedHelper(x: number): number {",
          "  return x + 1;",
          "}",
          "",
          "function unusedHelper(y: number): number {",
          "  const a = y * 2;",
          "  const b = a + 3;",
          "  const c = b * 4;",
          "  const d = c - 5;",
          "  const e = d + 6;",
          "  return e;",
          "}",
          "",
          "export const value = usedHelper(41);",
        ].join("\n"),
      );

      const defaultRes = await executeTool("cddm_detect_dead_code", {
        directory: tmpDir,
        min_tokens: 1,
        static_only: true,
      });
      expect(defaultRes.gate).toBeUndefined();

      const gatedRes = await executeTool("cddm_detect_dead_code", {
        directory: tmpDir,
        min_tokens: 1,
        static_only: true,
        fail_on_findings: true,
      });
      expect(gatedRes.gate).toBeDefined();
      expect(gatedRes.gate.passed).toBe(false);
      expect(gatedRes.gate.max_items).toBe(0);
    } finally {
      rmSync(tmpDir, { recursive: true, force: true });
    }
  }, 30000);

  it("should not report Next.js export default and config hooks as dead code (Issue #355)", async () => {
    const tmpDir = mkdtempSync(join(tmpdir(), "cddm-mcp-issue-355-"));
    try {
      mkdirSync(join(tmpDir, "app"), { recursive: true });
      await Bun.write(
        join(tmpDir, "app", "page.tsx"),
        "export default function HomePage() {\n  return <main><h1>Home</h1></main>;\n}\n",
      );
      await Bun.write(
        join(tmpDir, "app", "layout.tsx"),
        "export default function RootLayout({ children }: { children: unknown }) {\n  return <html><body>{children}</body></html>;\n}\n",
      );
      await Bun.write(
        join(tmpDir, "app", "robots.ts"),
        "export default function robots() {\n  return { rules: { userAgent: '*', allow: '/' } };\n}\n",
      );
      await Bun.write(
        join(tmpDir, "next.config.ts"),
        "const nextConfig = {\n  async redirects() {\n    return [{ source: '/a', destination: '/b', permanent: true }];\n  },\n};\nexport default nextConfig;\n",
      );

      const res = await executeTool("cddm_detect_dead_code", {
        directory: tmpDir,
        min_tokens: 5,
        static_only: true,
        detail: "full",
        fail_on_findings: true,
        max_items: 0,
      });

      expect(res.total_dead_items).toBe(0);
      expect(res.gate).toBeDefined();
      expect(res.gate.passed).toBe(true);
    } finally {
      rmSync(tmpDir, { recursive: true, force: true });
    }
  }, 30000);
});
