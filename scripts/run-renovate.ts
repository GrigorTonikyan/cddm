#!/usr/bin/env bun
/**
 * CDDM Self-Hosted Renovate Runner Wrapper
 *
 * Dynamically injects private Docker registry authentication into
 * `RENOVATE_HOST_RULES` using strict SSoT precedence (workflow env vars ->
 * .env -> git remote origin) without hardcoding hosts, owners, or secrets.
 */

import { resolve } from "node:path";
import { resolvePublisherConfig } from "./lib/publisher-config";
import { maskSecret } from "./publish-release";

export interface RenovateHostRule {
  hostType: string;
  matchHost: string;
  username?: string;
  password?: string;
  token?: string;
}

export interface RenovateRunOptions {
  workspaceRoot: string;
  dryRun: boolean;
  extraArgs: string[];
  env: Record<string, string | undefined>;
}

/**
 * Normalizes a registry URL or hostname into a bare host[:port] string
 * expected by Renovate's `hostRules[].matchHost`.
 */
export function normalizeRegistryHost(hostOrUrl: string): string {
  const trimmed = hostOrUrl.trim();
  if (!trimmed) return "";
  const withoutScheme = trimmed.replace(/^https?:\/\//i, "");
  return withoutScheme.split("/")[0]?.trim() ?? "";
}

/**
 * Builds Renovate `hostRules` by preserving any pre-existing rules from
 * `RENOVATE_HOST_RULES` and appending a Docker registry auth rule for the
 * authoritative VCS host when a credential token is present.
 */
export function buildRenovateHostRules(
  workspaceRoot: string,
  customEnv: Record<string, string | undefined> = process.env,
): RenovateHostRule[] {
  const existingRaw = customEnv.RENOVATE_HOST_RULES?.trim();
  let rules: RenovateHostRule[] = [];

  if (existingRaw) {
    let parsed: unknown;
    try {
      parsed = JSON.parse(existingRaw);
    } catch (err) {
      throw new Error(`Invalid JSON in RENOVATE_HOST_RULES: ${String(err)}`);
    }
    if (!Array.isArray(parsed)) {
      throw new Error("RENOVATE_HOST_RULES must be a JSON array.");
    }
    rules = parsed as RenovateHostRule[];
  }

  const password =
    customEnv.REGISTRY_TOKEN ||
    customEnv.RENOVATE_TOKEN ||
    customEnv.RELEASE_BOT_TOKEN ||
    customEnv.GITEA_TOKEN;

  if (!password) {
    return rules;
  }

  const pubConfig = resolvePublisherConfig(workspaceRoot, customEnv);
  const matchHost = normalizeRegistryHost(pubConfig.vcsHost);
  if (!matchHost) {
    return rules;
  }

  const alreadyConfigured = rules.some(
    (rule) =>
      rule.hostType === "docker" && normalizeRegistryHost(rule.matchHost ?? "") === matchHost,
  );
  if (alreadyConfigured) {
    return rules;
  }

  const username =
    customEnv.RENOVATE_DOCKER_USERNAME || customEnv.PUBLISHER || pubConfig.publisherId;
  rules.push({
    hostType: "docker",
    matchHost,
    username,
    password,
  });

  return rules;
}

/**
 * Builds the child process environment for `bunx renovate`, injecting
 * serialized `RENOVATE_HOST_RULES` when any rules are configured.
 */
export function buildRenovateEnv(
  workspaceRoot: string,
  customEnv: Record<string, string | undefined> = process.env,
): Record<string, string> {
  const env: Record<string, string> = {};
  for (const [key, value] of Object.entries(customEnv)) {
    if (value !== undefined) {
      env[key] = value;
    }
  }

  const rules = buildRenovateHostRules(workspaceRoot, customEnv);
  if (rules.length > 0) {
    env.RENOVATE_HOST_RULES = JSON.stringify(rules);
  }
  return env;
}

/**
 * Parses CLI flags safely, rejecting plaintext credential flags.
 */
export function parseArgs(
  args: string[],
  workspaceRoot: string = process.cwd(),
  customEnv: Record<string, string | undefined> = process.env,
): RenovateRunOptions {
  let dryRun = false;
  const extraArgs: string[] = [];

  for (let i = 0; i < args.length; i++) {
    const arg = args[i]!;
    if (
      arg === "--token" ||
      arg.startsWith("--token=") ||
      arg === "--password" ||
      arg.startsWith("--password=")
    ) {
      throw new Error(
        "Passing secrets via --token or --password CLI flags is prohibited; provide REGISTRY_TOKEN or RENOVATE_TOKEN via environment variables.",
      );
    }
    if (arg === "--dry-run") {
      dryRun = true;
    } else if (arg === "--workspace" && args[i + 1]) {
      workspaceRoot = resolve(args[++i]!);
    } else {
      extraArgs.push(arg);
    }
  }

  return {
    workspaceRoot,
    dryRun,
    extraArgs,
    env: customEnv,
  };
}

function defaultSpawnRenovate(cmd: string[], cwd: string, env: Record<string, string>): number {
  const proc = Bun.spawnSync(cmd, {
    cwd,
    env,
    stdout: "inherit",
    stderr: "inherit",
  });
  return proc.exitCode ?? 1;
}

export function runRenovate(
  options: RenovateRunOptions,
  spawnFn: (
    cmd: string[],
    cwd: string,
    env: Record<string, string>,
  ) => number = defaultSpawnRenovate,
): number {
  const rules = buildRenovateHostRules(options.workspaceRoot, options.env);
  const env = buildRenovateEnv(options.workspaceRoot, options.env);
  const dockerRules = rules.filter((r) => r.hostType === "docker");

  console.log("--> Initializing Self-Hosted Renovate Runner...");
  if (dockerRules.length > 0) {
    for (const rule of dockerRules) {
      const secret = rule.password || rule.token;
      const masked = secret ? maskSecret(secret) : "<none>";
      console.log(
        `Docker HostRule: ${rule.matchHost} (user: ${rule.username || "<none>"}, auth: ${masked})`,
      );
    }
  } else {
    console.log("Docker HostRule: none configured (no registry token provided)");
  }

  const cmd = ["bunx", "renovate", ...options.extraArgs];
  if (options.dryRun) {
    console.log(`[DRY-RUN] Would execute: ${cmd.join(" ")}`);
    return 0;
  }

  return spawnFn(cmd, options.workspaceRoot, env);
}

if (import.meta.main) {
  try {
    const options = parseArgs(process.argv.slice(2));
    const exitCode = runRenovate(options);
    process.exit(exitCode);
  } catch (err) {
    console.error("Fatal Renovate runner error:", err);
    process.exit(1);
  }
}
