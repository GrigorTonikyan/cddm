import { describe, expect, it } from "bun:test";
import {
  buildRenovateEnv,
  buildRenovateHostRules,
  normalizeRegistryHost,
  parseArgs,
  runRenovate,
} from "../run-renovate";

describe("Self-Hosted Renovate Runner Wrapper", () => {
  it("normalizes registry URLs and hostnames into bare matchHost values", () => {
    expect(normalizeRegistryHost("git.gt-web-dev.com")).toBe("git.gt-web-dev.com");
    expect(normalizeRegistryHost("https://git.gt-web-dev.com/api/v1")).toBe("git.gt-web-dev.com");
    expect(normalizeRegistryHost("http://registry.local:5000/")).toBe("registry.local:5000");
    expect(normalizeRegistryHost("   ")).toBe("");
  });

  it("builds Docker hostRules dynamically from env vars without hardcoding", () => {
    const rules = buildRenovateHostRules(process.cwd(), {
      GITEA_HOST: "https://git.example.com/",
      GITEA_REPO: "acme/cddm",
      PUBLISHER: "acme-bot",
      REGISTRY_TOKEN: "dummy-reg-val",
    });

    expect(rules).toEqual([
      {
        hostType: "docker",
        matchHost: "git.example.com",
        username: "acme-bot",
        password: "dummy-reg-val",
      },
    ]);
  });

  it("falls back to RENOVATE_TOKEN when REGISTRY_TOKEN is absent", () => {
    const rules = buildRenovateHostRules(process.cwd(), {
      GITHUB_SERVER_URL: "https://git.example.org",
      GITHUB_REPOSITORY: "org/app",
      GITHUB_REPOSITORY_OWNER: "org",
      RENOVATE_TOKEN: "dummy-ren-val",
    });

    expect(rules).toHaveLength(1);
    expect(rules[0]?.matchHost).toBe("git.example.org");
    expect(rules[0]?.username).toBe("org");
    expect(rules[0]?.password).toBe("dummy-ren-val");
  });

  it("preserves existing RENOVATE_HOST_RULES and avoids duplicating the same docker host", () => {
    const existing = [
      {
        hostType: "docker",
        matchHost: "git.example.com",
        username: "custom-user",
        password: "custom-password",
      },
      {
        hostType: "npm",
        matchHost: "npm.example.com",
        token: "npm-tok",
      },
    ];

    const rules = buildRenovateHostRules(process.cwd(), {
      GITEA_HOST: "git.example.com",
      GITEA_REPO: "acme/cddm",
      REGISTRY_TOKEN: "ignored-because-duplicate",
      RENOVATE_HOST_RULES: JSON.stringify(existing),
    });

    expect(rules).toEqual(existing);
  });

  it("returns empty rules when no auth token is present", () => {
    const rules = buildRenovateHostRules(process.cwd(), {
      GITEA_HOST: "git.example.com",
      GITEA_REPO: "acme/cddm",
    });
    expect(rules).toEqual([]);
  });

  it("rejects plaintext --token and --password CLI flags", () => {
    expect(() => parseArgs(["--token", "abc"])).toThrow("prohibited");
    expect(() => parseArgs(["--token=abc"])).toThrow("prohibited");
    expect(() => parseArgs(["--password", "abc"])).toThrow("prohibited");
    expect(() => parseArgs(["--password=abc"])).toThrow("prohibited");
    const parsed = parseArgs(["--dry-run", "--platform", "gitea"]);
    expect(parsed.dryRun).toBe(true);
    expect(parsed.extraArgs).toEqual(["--platform", "gitea"]);
  });

  it("skips spawning in dry-run mode and passes serialized hostRules when executing", () => {
    let called = false;
    let capturedCmd: string[] = [];
    let capturedEnv: Record<string, string> = {};

    const envInput = {
      GITEA_HOST: "git.example.com",
      GITEA_REPO: "acme/cddm",
      PUBLISHER: "acme",
      REGISTRY_TOKEN: "dummy-tok-val",
    };

    const dryExit = runRenovate(
      { workspaceRoot: process.cwd(), dryRun: true, extraArgs: [], env: envInput },
      () => {
        called = true;
        return 0;
      },
    );
    expect(dryExit).toBe(0);
    expect(called).toBe(false);

    const runExit = runRenovate(
      {
        workspaceRoot: process.cwd(),
        dryRun: false,
        extraArgs: ["--dry-run=lookup"],
        env: envInput,
      },
      (cmd, _cwd, env) => {
        called = true;
        capturedCmd = cmd;
        capturedEnv = env;
        return 0;
      },
    );
    expect(runExit).toBe(0);
    expect(called).toBe(true);
    expect(capturedCmd).toEqual(["bunx", "renovate", "--dry-run=lookup"]);
    expect(capturedEnv.RENOVATE_HOST_RULES).toBe(
      buildRenovateEnv(process.cwd(), envInput).RENOVATE_HOST_RULES,
    );
  });
});
