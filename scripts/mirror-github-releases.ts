#!/usr/bin/env bun
/**
 * GitHub Release & Artifact Mirror Backfill CLI
 *
 * Mirrors existing Gitea releases and prebuilt artifacts to a configured
 * GitHub push-mirror repository without using GitHub Actions or recompiling.
 * Supports single-tag (--tag vX.Y.Z) and full historical backfill (--all).
 */

import { existsSync, mkdtempSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
import {
  adaptReleaseNotesForGitHub,
  discoverGitHubMirrorSlug,
  ensureTagSyncedOnGitHub,
  resolveGitHubMirrorToken,
  syncSingleReleaseToGitHub,
  verifyChecksumsInDir,
  type MirrorReleaseOutcome,
} from "./lib/github-mirror";
import { GITEA_TOKEN } from "./lib/gitea-client";
import { resolvePublisherConfig } from "./lib/publisher-config";
import { generateReleaseNotes } from "./lib/release-notes-engine";
import { type GiteaReleaseResponse, isReleaseAsset, maskSecret } from "./publish-release";

export interface MirrorCliOptions {
  giteaHost: string;
  giteaRepo: string;
  giteaToken?: string;
  githubRepo?: string;
  githubToken?: string;
  tag?: string;
  targetSha?: string;
  ensureTag: boolean;
  all: boolean;
  limit: number;
  distDir?: string;
  dryRun: boolean;
  forceAssets: boolean;
}

export function parseArgs(args: string[]): MirrorCliOptions {
  const pubConfig = resolvePublisherConfig();
  const giteaToken =
    process.env.RELEASE_BOT_TOKEN ||
    process.env.GITEA_TOKEN ||
    (GITEA_TOKEN !== "token-placeholder" ? GITEA_TOKEN : undefined);
  let giteaHost = process.env.GITEA_HOST || pubConfig.vcsHost;
  let giteaRepo = process.env.GITEA_REPO || pubConfig.vcsRepo;
  const flags = new Set<string>();
  const values: Record<string, string> = {};

  for (let i = 0; i < args.length; i++) {
    const arg = args[i] ?? "";
    if (arg === "--token" || arg.startsWith("--token=")) {
      throw new Error(
        "Passing secrets via --token CLI flags is prohibited; provide GH_MIRROR_TOKEN via environment or gh CLI.",
      );
    }
    if (
      arg === "--dry-run" ||
      arg === "--all" ||
      arg === "--backfill" ||
      arg === "--force-assets" ||
      arg === "--ensure-tag"
    ) {
      flags.add(arg);
      continue;
    }
    const nextVal = args[i + 1];
    if (arg.startsWith("--") && nextVal !== undefined) {
      values[arg] = nextVal;
      i++;
    }
  }

  const parsedLimit = Number.parseInt(values["--limit"] ?? "", 10);

  return {
    giteaHost: values["--host"] ?? giteaHost,
    giteaRepo: values["--repo"] ?? giteaRepo,
    giteaToken,
    githubRepo: values["--github-repo"] ?? process.env.GITHUB_MIRROR_REPO,
    githubToken: resolveGitHubMirrorToken(),
    tag: values["--tag"],
    targetSha: values["--target-sha"],
    ensureTag: flags.has("--ensure-tag"),
    all: flags.has("--all") || flags.has("--backfill"),
    limit: Number.isFinite(parsedLimit) && parsedLimit > 0 ? parsedLimit : 50,
    distDir: values["--dist-dir"],
    dryRun: flags.has("--dry-run"),
    forceAssets: flags.has("--force-assets"),
  };
}

export function compareSemverTags(a: string, b: string): number {
  const parse = (tag: string): [number, number, number, string] => {
    const clean = tag.replace(/^v/, "");
    const [core, pre = ""] = clean.split("-", 2);
    const parts = (core || "0.0.0").split(".").map((n) => Number.parseInt(n, 10) || 0);
    return [parts[0] ?? 0, parts[1] ?? 0, parts[2] ?? 0, pre];
  };
  const pa = parse(a);
  const pb = parse(b);
  for (let i = 0; i < 3; i++) {
    if (pa[i] !== pb[i]) return (pa[i] as number) - (pb[i] as number);
  }
  if (pa[3] === pb[3]) return 0;
  if (pa[3] === "") return 1;
  if (pb[3] === "") return -1;
  return pa[3].localeCompare(pb[3]);
}

function giteaHeaders(token?: string): Record<string, string> {
  const headers: Record<string, string> = { Accept: "application/json" };
  if (token && token !== "token-placeholder") {
    headers.Authorization = token.includes(".") ? `Bearer ${token}` : `token ${token}`;
  }
  return headers;
}

export async function fetchGiteaReleases(options: {
  host: string;
  repo: string;
  token?: string;
  tag?: string;
  limit?: number;
  fetchFn?: typeof fetch;
}): Promise<GiteaReleaseResponse[]> {
  const fetchFn = options.fetchFn ?? fetch;
  const headers = giteaHeaders(options.token);

  if (options.tag) {
    const res = await fetchFn(
      `https://${options.host}/api/v1/repos/${options.repo}/releases/tags/${encodeURIComponent(options.tag)}`,
      { headers },
    );
    if (!res.ok) {
      throw new Error(`Failed to fetch Gitea release '${options.tag}' (${res.status})`);
    }
    return [(await res.json()) as GiteaReleaseResponse];
  }

  const allReleases: GiteaReleaseResponse[] = [];
  const perPage = Math.min(options.limit ?? 50, 50);
  let page = 1;
  while (allReleases.length < (options.limit ?? 50)) {
    const res = await fetchFn(
      `https://${options.host}/api/v1/repos/${options.repo}/releases?page=${page}&limit=${perPage}`,
      { headers },
    );
    if (!res.ok) {
      throw new Error(`Failed to list Gitea releases (${res.status})`);
    }
    const batch = (await res.json()) as GiteaReleaseResponse[];
    if (!Array.isArray(batch) || batch.length === 0) break;
    allReleases.push(...batch);
    if (batch.length < perPage) break;
    page++;
  }
  return allReleases.slice(0, options.limit ?? 50);
}

async function downloadGiteaAssets(
  release: GiteaReleaseResponse,
  host: string,
  repo: string,
  destDir: string,
  token?: string,
  fetchFn: typeof fetch = fetch,
): Promise<string[]> {
  const downloaded: string[] = [];
  const headers = giteaHeaders(token);
  for (const asset of release.assets || []) {
    if (!isReleaseAsset(asset.name)) continue;
    const downloadUrl =
      asset.browser_download_url ||
      asset.download_url ||
      `https://${host}/${repo}/releases/download/${encodeURIComponent(release.tag_name)}/${encodeURIComponent(asset.name)}`;
    const res = await fetchFn(downloadUrl, { headers });
    if (!res.ok) {
      throw new Error(
        `Failed to download existing Gitea asset '${asset.name}' for ${release.tag_name} (${res.status})`,
      );
    }
    const bytes = new Uint8Array(await res.arrayBuffer());
    const outPath = join(destDir, basename(asset.name));
    writeFileSync(outPath, bytes);
    downloaded.push(outPath);
  }
  return downloaded;
}

export async function runMirrorPipeline(
  options: MirrorCliOptions,
): Promise<MirrorReleaseOutcome[]> {
  const githubRepo = await discoverGitHubMirrorSlug({
    host: options.giteaHost,
    repo: options.giteaRepo,
    token: options.giteaToken,
    overrideRepo: options.githubRepo,
  });

  if (!githubRepo) {
    throw new Error(
      `Could not resolve GitHub push mirror for ${options.giteaRepo}. Configure a GitHub push mirror or pass --github-repo.`,
    );
  }

  if (!options.dryRun && !options.githubToken) {
    throw new Error(
      "Missing GitHub authentication token. Set GH_MIRROR_TOKEN or authenticate with `gh auth login`.",
    );
  }

  console.log(
    `--> Mirroring releases from ${options.giteaHost}/${options.giteaRepo} -> github.com/${githubRepo}`,
  );
  if (options.githubToken) {
    console.log(`    GitHub Auth: ${maskSecret(options.githubToken)}`);
  }

  const rawReleases = await fetchGiteaReleases({
    host: options.giteaHost,
    repo: options.giteaRepo,
    token: options.giteaToken,
    tag: options.tag,
    limit: options.limit,
  });

  const releases = rawReleases
    .filter((r) => !r.draft && /^v?\d+\.\d+\.\d+/.test(r.tag_name))
    .sort((a, b) => compareSemverTags(a.tag_name, b.tag_name));

  if (releases.length === 0) {
    console.log("[INFO] No eligible non-draft semver Gitea releases found to mirror.");
    return [];
  }

  const latestTag = releases[releases.length - 1]!.tag_name;
  const outcomes: MirrorReleaseOutcome[] = [];

  for (const rel of releases) {
    const cleanVer = rel.tag_name.replace(/^v/, "");
    const rawBody =
      rel.body && rel.body.trim().length >= 100
        ? rel.body
        : generateReleaseNotes(cleanVer, {
            milestoneTitle: rel.name,
            mirrorHost: "github.com",
            mirrorRepo: githubRepo,
          });
    const ghBody = adaptReleaseNotesForGitHub(
      rawBody,
      options.giteaHost,
      options.giteaRepo,
      githubRepo,
    );

    const workDir = options.distDir
      ? resolve(process.cwd(), options.distDir)
      : mkdtempSync(join(tmpdir(), "cddm-gh-mirror-"));
    try {
      let assetPaths: string[] = [];
      if (options.distDir) {
        if (existsSync(workDir)) {
          assetPaths = readdirSync(workDir)
            .map((f) => join(workDir, f))
            .filter((p) => statSync(p).isFile() && isReleaseAsset(basename(p)));
          verifyChecksumsInDir(workDir);
        }
      } else if (!options.dryRun && (rel.assets?.length ?? 0) > 0) {
        assetPaths = await downloadGiteaAssets(
          rel,
          options.giteaHost,
          options.giteaRepo,
          workDir,
          options.giteaToken,
        );
        verifyChecksumsInDir(workDir);
      } else if (options.dryRun) {
        assetPaths = (rel.assets || []).filter((a) => isReleaseAsset(a.name)).map((a) => a.name);
      }

      const outcome = await syncSingleReleaseToGitHub({
        giteaHost: options.giteaHost,
        giteaRepo: options.giteaRepo,
        giteaToken: options.giteaToken,
        githubRepo,
        githubToken: options.githubToken || "",
        tag: rel.tag_name,
        title: rel.name || `Release ${rel.tag_name}`,
        body: ghBody,
        draft: false,
        prerelease: rel.prerelease || rel.tag_name.includes("-"),
        makeLatest: rel.tag_name === latestTag && !rel.prerelease,
        forceAssets: options.forceAssets,
        assetPaths,
        dryRun: options.dryRun,
      });

      outcomes.push(outcome);
      const verb = options.dryRun ? "[DRY-RUN]" : outcome.created ? "[CREATED]" : "[UPDATED]";
      console.log(
        `  ${verb} ${outcome.tag} -> ${outcome.htmlUrl} (${outcome.uploadedAssets.length} asset(s))`,
      );
    } finally {
      if (!options.distDir) {
        rmSync(workDir, { recursive: true, force: true });
      }
    }
  }

  return outcomes;
}

async function ensureMirrorTagOnly(options: MirrorCliOptions): Promise<void> {
  if (!options.tag) {
    throw new Error("Specify --tag <vX.Y.Z> with --ensure-tag.");
  }
  const githubRepo = await discoverGitHubMirrorSlug({
    host: options.giteaHost,
    repo: options.giteaRepo,
    token: options.giteaToken,
    overrideRepo: options.githubRepo,
  });
  if (!githubRepo) {
    throw new Error(
      `Could not resolve GitHub push mirror for ${options.giteaRepo}. Configure a GitHub push mirror or pass --github-repo.`,
    );
  }
  if (!options.githubToken) {
    throw new Error(
      "Missing GitHub authentication token. Set GH_MIRROR_TOKEN or authenticate with `gh auth login`.",
    );
  }
  await ensureTagSyncedOnGitHub({
    giteaHost: options.giteaHost,
    giteaRepo: options.giteaRepo,
    giteaToken: options.giteaToken,
    githubRepo,
    githubToken: options.githubToken,
    tag: options.tag,
    targetSha: options.targetSha,
  });
  console.log(`[PASS] Confirmed tag ${options.tag} on github.com/${githubRepo}`);
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  if (options.ensureTag) {
    await ensureMirrorTagOnly(options);
    return;
  }
  if (!options.tag && !options.all) {
    throw new Error("Specify either --tag <vX.Y.Z> or --all to mirror Gitea releases to GitHub.");
  }
  const outcomes = await runMirrorPipeline(options);
  console.log(`\n[SUCCESS] Mirrored ${outcomes.length} release(s) to GitHub.`);
}

if (import.meta.main) {
  main().catch((err) => {
    console.error("Fatal GitHub release mirror error:", err);
    process.exit(1);
  });
}
