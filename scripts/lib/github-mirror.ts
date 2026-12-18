import { createHash } from "node:crypto";
import { basename, join } from "node:path";
import { existsSync, readFileSync, statSync } from "node:fs";
import { isValidSha256Digest, parseSha256SumsValidated } from "./distribution-manifests";

export interface GiteaPushMirror {
  remote_name?: string;
  remote_address?: string;
  sync_on_commit?: boolean;
}

export interface GitHubReleaseRecord {
  id: number;
  tag_name: string;
  name?: string;
  body?: string;
  html_url?: string;
  upload_url?: string;
  draft?: boolean;
  prerelease?: boolean;
  assets?: Array<{ id: number; name: string; size?: number }>;
}

export interface MirrorReleaseParams {
  giteaHost: string;
  giteaRepo: string;
  giteaToken?: string;
  githubRepo: string;
  githubToken: string;
  tag: string;
  title: string;
  body: string;
  draft?: boolean;
  prerelease?: boolean;
  makeLatest?: boolean;
  forceAssets?: boolean;
  targetSha?: string;
  assetPaths: string[];
  dryRun?: boolean;
  ghApiBase?: string;
  ghUploadBase?: string;
  fetchFn?: typeof fetch;
}

export interface MirrorReleaseOutcome {
  tag: string;
  releaseId: number;
  htmlUrl: string;
  created: boolean;
  uploadedAssets: string[];
}

export function parseGitHubRepoSlug(raw: string): string | null {
  let cleaned = raw.trim();
  cleaned = cleaned.split("#")[0] ?? "";
  cleaned = cleaned.split("?")[0] ?? "";
  cleaned = cleaned.replace(/\/+$/, "").replace(/\.git$/, "");
  if (/^[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+$/.test(cleaned)) {
    return cleaned;
  }
  const match = /github\.com[:/]([^/]+\/[^/]+)$/.exec(cleaned);
  return match?.[1] ?? null;
}

export async function discoverGitHubMirrorSlug(options: {
  host: string;
  repo: string;
  token?: string;
  overrideRepo?: string;
  fetchFn?: typeof fetch;
}): Promise<string | null> {
  const override = options.overrideRepo || process.env.GITHUB_MIRROR_REPO;
  if (override) {
    return parseGitHubRepoSlug(override);
  }

  const fetchFn = options.fetchFn ?? fetch;
  const headers: Record<string, string> = { Accept: "application/json" };
  if (options.token && options.token !== "token-placeholder") {
    headers.Authorization = options.token.includes(".")
      ? `Bearer ${options.token}`
      : `token ${options.token}`;
  }

  const res = await fetchFn(`https://${options.host}/api/v1/repos/${options.repo}/push_mirrors`, {
    headers,
  });
  if (!res.ok) {
    return null;
  }
  const mirrors = (await res.json()) as GiteaPushMirror[];
  if (!Array.isArray(mirrors)) {
    return null;
  }
  for (const mirror of mirrors) {
    if (mirror.remote_address && mirror.remote_address.toLowerCase().includes("github.com")) {
      const slug = parseGitHubRepoSlug(mirror.remote_address);
      if (slug) return slug;
    }
  }
  return null;
}

export function resolveGitHubMirrorToken(
  customEnv: Record<string, string | undefined> = process.env,
): string | undefined {
  const envToken = customEnv.GH_MIRROR_TOKEN || customEnv.GITHUB_MIRROR_TOKEN;
  if (envToken && envToken.trim()) {
    return envToken.trim();
  }
  try {
    const proc = Bun.spawnSync(["gh", "auth", "token"], {
      stdout: "pipe",
      stderr: "pipe",
      env: { ...process.env, GH_PROMPT_DISABLED: "1" },
    });
    if (proc.exitCode === 0) {
      const token = proc.stdout.toString().trim();
      if (token) return token;
    }
  } catch {
    // gh CLI unavailable
  }
  return undefined;
}

export function adaptReleaseNotesForGitHub(
  body: string,
  giteaHost: string,
  giteaRepo: string,
  githubRepo: string,
): string {
  const giteaDownloadPrefix = `https://${giteaHost}/${giteaRepo}/releases/download/`;
  const githubDownloadPrefix = `https://github.com/${githubRepo}/releases/download/`;
  return body.split(giteaDownloadPrefix).join(githubDownloadPrefix);
}

export function computeFileSha256(filePath: string): string {
  const hash = createHash("sha256");
  hash.update(readFileSync(filePath));
  return hash.digest("hex").toLowerCase();
}

export function verifyChecksumsInDir(dirPath: string): void {
  const sumsPath = join(dirPath, "SHA256SUMS.txt");
  if (!existsSync(sumsPath)) {
    return;
  }
  const map = parseSha256SumsValidated(readFileSync(sumsPath, "utf-8"));
  for (const [filename, expected] of map.entries()) {
    if (!isValidSha256Digest(expected)) {
      throw new Error(`Invalid SHA-256 digest for ${filename}`);
    }
    const candidate = join(dirPath, filename);
    if (existsSync(candidate) && statSync(candidate).isFile()) {
      const actual = computeFileSha256(candidate);
      if (actual !== expected.toLowerCase()) {
        throw new Error(`SHA-256 mismatch for ${filename}: expected ${expected}, got ${actual}`);
      }
    }
  }
}

function githubHeaders(token: string, contentType?: string): Record<string, string> {
  const headers: Record<string, string> = {
    Authorization: `Bearer ${token}`,
    Accept: "application/vnd.github+json",
    "X-GitHub-Api-Version": "2022-11-28",
    "User-Agent": "cddm-github-release-mirror/1.0",
  };
  if (contentType) {
    headers["Content-Type"] = contentType;
  }
  return headers;
}

export async function ensureTagSyncedOnGitHub(options: {
  giteaHost: string;
  giteaRepo: string;
  giteaToken?: string;
  githubRepo: string;
  githubToken: string;
  tag: string;
  targetSha?: string;
  ghApiBase?: string;
  fetchFn?: typeof fetch;
  pollAttempts?: number;
  pollDelayMs?: number;
}): Promise<void> {
  const fetchFn = options.fetchFn ?? fetch;
  const ghApiBase = (options.ghApiBase || "https://api.github.com").replace(/\/+$/, "");
  const tagEnc = encodeURIComponent(options.tag);
  const tagUrl = `${ghApiBase}/repos/${options.githubRepo}/git/ref/tags/${tagEnc}`;

  const checkRes = await fetchFn(tagUrl, { headers: githubHeaders(options.githubToken) });
  if (checkRes.ok) {
    return;
  }

  const giteaHeaders: Record<string, string> = { Accept: "application/json" };
  if (options.giteaToken && options.giteaToken !== "token-placeholder") {
    giteaHeaders.Authorization = options.giteaToken.includes(".")
      ? `Bearer ${options.giteaToken}`
      : `token ${options.giteaToken}`;
  }
  try {
    const syncRes = await fetchFn(
      `https://${options.giteaHost}/api/v1/repos/${options.giteaRepo}/push_mirrors-sync`,
      {
        method: "POST",
        headers: giteaHeaders,
      },
    );
    if (!syncRes.ok) {
      const detail = (await syncRes.text().catch(() => "")).slice(0, 200);
      console.warn(
        `[WARN] Gitea push_mirrors-sync returned HTTP ${syncRes.status}${detail ? `: ${detail}` : ""}`,
      );
    }
  } catch (err) {
    console.warn(`[WARN] Gitea push_mirrors-sync request failed: ${String(err)}`);
  }

  const attempts = options.pollAttempts ?? 12;
  const delayMs = options.pollDelayMs ?? 5000;
  for (let i = 0; i < attempts; i++) {
    if (delayMs > 0) {
      await new Promise((r) => setTimeout(r, delayMs));
    }
    const pollRes = await fetchFn(tagUrl, { headers: githubHeaders(options.githubToken) });
    if (pollRes.ok) {
      return;
    }
  }

  if (options.targetSha) {
    const commitRes = await fetchFn(
      `${ghApiBase}/repos/${options.githubRepo}/commits/${encodeURIComponent(options.targetSha)}`,
      { headers: githubHeaders(options.githubToken) },
    );
    if (commitRes.ok) {
      const createRefRes = await fetchFn(`${ghApiBase}/repos/${options.githubRepo}/git/refs`, {
        method: "POST",
        headers: githubHeaders(options.githubToken, "application/json"),
        body: JSON.stringify({ ref: `refs/tags/${options.tag}`, sha: options.targetSha }),
      });
      if (createRefRes.ok || createRefRes.status === 422) {
        const verifyRes = await fetchFn(tagUrl, { headers: githubHeaders(options.githubToken) });
        if (verifyRes.ok) {
          return;
        }
      }
    }
  }

  throw new Error(
    `Tag '${options.tag}' was not found on GitHub mirror '${options.githubRepo}' after push_mirrors-sync.`,
  );
}

function resolveAssetContentType(fileName: string): string {
  const lower = fileName.toLowerCase();
  if (lower.endsWith(".json")) return "application/json";
  if (lower.endsWith(".txt") || lower === "sha256sums") return "text/plain; charset=utf-8";
  return "application/octet-stream";
}

export async function syncSingleReleaseToGitHub(
  params: MirrorReleaseParams,
): Promise<MirrorReleaseOutcome> {
  const fetchFn = params.fetchFn ?? fetch;
  const ghApiBase = (params.ghApiBase || "https://api.github.com").replace(/\/+$/, "");
  const ghUploadBase = (params.ghUploadBase || "https://uploads.github.com").replace(/\/+$/, "");
  const assetNames = params.assetPaths.map((p) => basename(p));

  if (params.dryRun) {
    return {
      tag: params.tag,
      releaseId: 0,
      htmlUrl: `https://github.com/${params.githubRepo}/releases/tag/${params.tag}`,
      created: true,
      uploadedAssets: assetNames,
    };
  }

  await ensureTagSyncedOnGitHub({
    giteaHost: params.giteaHost,
    giteaRepo: params.giteaRepo,
    giteaToken: params.giteaToken,
    githubRepo: params.githubRepo,
    githubToken: params.githubToken,
    tag: params.tag,
    targetSha: params.targetSha,
    ghApiBase,
    fetchFn,
  });

  const tagEnc = encodeURIComponent(params.tag);
  let existing: GitHubReleaseRecord | null = null;
  const byTagRes = await fetchFn(
    `${ghApiBase}/repos/${params.githubRepo}/releases/tags/${tagEnc}`,
    { headers: githubHeaders(params.githubToken) },
  );
  if (byTagRes.ok) {
    existing = (await byTagRes.json()) as GitHubReleaseRecord;
  }

  const payload: Record<string, unknown> = {
    tag_name: params.tag,
    name: params.title,
    body: params.body,
    draft: Boolean(params.draft),
    prerelease: Boolean(params.prerelease),
  };
  if (params.makeLatest !== undefined) {
    payload.make_latest = params.makeLatest ? "true" : "false";
  }

  let release: GitHubReleaseRecord;
  let created = false;
  if (existing) {
    const patchRes = await fetchFn(
      `${ghApiBase}/repos/${params.githubRepo}/releases/${existing.id}`,
      {
        method: "PATCH",
        headers: githubHeaders(params.githubToken, "application/json"),
        body: JSON.stringify(payload),
      },
    );
    if (!patchRes.ok) {
      throw new Error(
        `Failed to update GitHub release ${params.tag} (${patchRes.status}): ${await patchRes.text()}`,
      );
    }
    release = (await patchRes.json()) as GitHubReleaseRecord;
  } else {
    const postRes = await fetchFn(`${ghApiBase}/repos/${params.githubRepo}/releases`, {
      method: "POST",
      headers: githubHeaders(params.githubToken, "application/json"),
      body: JSON.stringify(payload),
    });
    if (!postRes.ok) {
      throw new Error(
        `Failed to create GitHub release ${params.tag} (${postRes.status}): ${await postRes.text()}`,
      );
    }
    release = (await postRes.json()) as GitHubReleaseRecord;
    created = true;
  }

  const existingAssetsRes = await fetchFn(
    `${ghApiBase}/repos/${params.githubRepo}/releases/${release.id}/assets?per_page=100`,
    { headers: githubHeaders(params.githubToken) },
  );
  const existingAssets = existingAssetsRes.ok
    ? ((await existingAssetsRes.json()) as Array<{ id: number; name: string; size?: number }>)
    : [];

  const uploadUrlBase = (
    release.upload_url || `${ghUploadBase}/repos/${params.githubRepo}/releases/${release.id}/assets`
  ).split("{")[0]!;

  for (const filePath of params.assetPaths) {
    const fileName = basename(filePath);
    const localSize = statSync(filePath).size;
    const stale = existingAssets.find((a) => a.name === fileName);
    if (stale && !params.forceAssets && stale.size === localSize) {
      continue;
    }
    if (stale) {
      await fetchFn(`${ghApiBase}/repos/${params.githubRepo}/releases/assets/${stale.id}`, {
        method: "DELETE",
        headers: githubHeaders(params.githubToken),
      });
    }
    const data = readFileSync(filePath);
    const uploadRes = await fetchFn(`${uploadUrlBase}?name=${encodeURIComponent(fileName)}`, {
      method: "POST",
      headers: githubHeaders(params.githubToken, resolveAssetContentType(fileName)),
      body: data,
    });
    if (!uploadRes.ok) {
      throw new Error(
        `Failed to upload asset '${fileName}' to GitHub release ${params.tag} (${uploadRes.status}): ${await uploadRes.text()}`,
      );
    }
  }

  return {
    tag: params.tag,
    releaseId: release.id,
    htmlUrl:
      release.html_url || `https://github.com/${params.githubRepo}/releases/tag/${params.tag}`,
    created,
    uploadedAssets: assetNames,
  };
}
