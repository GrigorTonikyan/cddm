import { createHash } from "node:crypto";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "bun:test";
import {
  adaptReleaseNotesForGitHub,
  discoverGitHubMirrorSlug,
  ensureTagSyncedOnGitHub,
  parseGitHubRepoSlug,
  syncSingleReleaseToGitHub,
  verifyChecksumsInDir,
} from "../lib/github-mirror";
import { compareSemverTags, parseArgs } from "../mirror-github-releases";

describe("GitHub Release Mirror Engine", () => {
  it("should parse GitHub slugs from HTTPS, SSH, and owner/repo strings", () => {
    expect(parseGitHubRepoSlug("https://github.com/octocat/cddm.git")).toBe("octocat/cddm");
    expect(parseGitHubRepoSlug("git@github.com:octocat/cddm.git")).toBe("octocat/cddm");
    expect(parseGitHubRepoSlug("octocat/cddm")).toBe("octocat/cddm");
    expect(parseGitHubRepoSlug("https://git.example.com/org/repo.git")).toBeNull();
  });

  it("should reject --token CLI arguments and parse mirror CLI flags", () => {
    expect(() => parseArgs(["--token", "secret"])).toThrow("prohibited");
    expect(() => parseArgs(["--token=secret"])).toThrow("prohibited");

    const opts = parseArgs([
      "--tag",
      "v4.15.1",
      "--target-sha",
      "abc1234",
      "--ensure-tag",
      "--github-repo",
      "octocat/cddm",
      "--limit",
      "25",
      "--dry-run",
      "--force-assets",
    ]);
    expect(opts.tag).toBe("v4.15.1");
    expect(opts.targetSha).toBe("abc1234");
    expect(opts.ensureTag).toBe(true);
    expect(opts.githubRepo).toBe("octocat/cddm");
    expect(opts.limit).toBe(25);
    expect(opts.dryRun).toBe(true);
    expect(opts.forceAssets).toBe(true);
  });

  it("should sort semver tags chronologically including prereleases", () => {
    const sorted = ["v4.15.0", "v4.15.1-rc.1", "v4.15.1", "v0.1.2", "v4.14.0"].sort(
      compareSemverTags,
    );
    expect(sorted).toEqual(["v0.1.2", "v4.14.0", "v4.15.0", "v4.15.1-rc.1", "v4.15.1"]);
  });

  it("should discover GitHub push mirror slug dynamically from Gitea API", async () => {
    const slug = await discoverGitHubMirrorSlug({
      host: "git.example.com",
      repo: "gt-dev/cddm",
      fetchFn: (async () =>
        new Response(
          JSON.stringify([
            { remote_address: "https://gitlab.example.com/gt-dev/cddm.git" },
            { remote_address: "https://github.com/octocat/cddm.git" },
          ]),
          { status: 200, headers: { "Content-Type": "application/json" } },
        )) as unknown as typeof fetch,
    });
    expect(slug).toBe("octocat/cddm");
  });

  it("should rewrite Gitea download links to GitHub release asset URLs", () => {
    const giteaNotes =
      "Download: https://git.example.com/gt-dev/cddm/releases/download/v4.15.1/cddm.tar.gz\nPortal: https://git.example.com/gt-dev/cddm";
    const ghNotes = adaptReleaseNotesForGitHub(
      giteaNotes,
      "git.example.com",
      "gt-dev/cddm",
      "octocat/cddm",
    );
    expect(ghNotes).toContain(
      "https://github.com/octocat/cddm/releases/download/v4.15.1/cddm.tar.gz",
    );
    expect(ghNotes).toContain("https://git.example.com/gt-dev/cddm");
  });

  it("should verify SHA256SUMS.txt digests and reject mismatches", () => {
    const dir = join(tmpdir(), `cddm-gh-mirror-sha-${Date.now()}`);
    mkdirSync(dir, { recursive: true });
    try {
      const payload = Buffer.from("binary-bytes");
      const digest = createHash("sha256").update(payload).digest("hex");
      writeFileSync(join(dir, "cddm.tar.gz"), payload);
      writeFileSync(join(dir, "SHA256SUMS.txt"), `${digest}  cddm.tar.gz\n`);
      expect(() => verifyChecksumsInDir(dir)).not.toThrow();

      writeFileSync(join(dir, "SHA256SUMS.txt"), `${"a".repeat(64)}  cddm.tar.gz\n`);
      expect(() => verifyChecksumsInDir(dir)).toThrow("SHA-256 mismatch");
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it("should trigger push_mirrors-sync when tag is not yet present on GitHub", async () => {
    const calls: string[] = [];
    let tagChecks = 0;
    await ensureTagSyncedOnGitHub({
      giteaHost: "git.example.com",
      giteaRepo: "gt-dev/cddm",
      giteaToken: "gitea-tok", // gitleaks:allow — unit test fixture
      githubRepo: "octocat/cddm",
      githubToken: "gh-tok", // gitleaks:allow — unit test fixture
      tag: "v4.15.1",
      ghApiBase: "https://api.github.example",
      pollAttempts: 2,
      pollDelayMs: 0,
      fetchFn: (async (input: string | URL | Request, init?: RequestInit) => {
        const url = String(input);
        calls.push(`${init?.method || "GET"} ${url}`);
        if (url.includes("/git/ref/tags/")) {
          tagChecks++;
          return new Response("{}", { status: tagChecks >= 2 ? 200 : 404 });
        }
        return new Response("{}", { status: 200 });
      }) as typeof fetch,
    });

    expect(calls).toContain(
      "POST https://git.example.com/api/v1/repos/gt-dev/cddm/push_mirrors-sync",
    );
    expect(tagChecks).toBe(2);
  });

  it("should fall back to GitHub git/refs API using targetSha when push_mirrors-sync lags", async () => {
    const calls: string[] = [];
    let tagExists = false;
    await ensureTagSyncedOnGitHub({
      giteaHost: "git.example.com",
      giteaRepo: "gt-dev/cddm",
      giteaToken: "gitea-tok", // gitleaks:allow — unit test fixture
      githubRepo: "octocat/cddm",
      githubToken: "gh-tok", // gitleaks:allow — unit test fixture
      tag: "v4.16.2",
      targetSha: "deadbeef1234",
      ghApiBase: "https://api.github.example",
      pollAttempts: 1,
      pollDelayMs: 0,
      fetchFn: (async (input: string | URL | Request, init?: RequestInit) => {
        const url = String(input);
        const method = init?.method || "GET";
        calls.push(`${method} ${url}`);
        if (method === "POST" && url.endsWith("/push_mirrors-sync")) {
          return new Response("forbidden", { status: 403 });
        }
        if (method === "GET" && url.includes("/commits/deadbeef1234")) {
          return new Response("{}", { status: 200 });
        }
        if (method === "POST" && url.endsWith("/git/refs")) {
          tagExists = true;
          return new Response(JSON.stringify({ ref: "refs/tags/v4.16.2" }), { status: 201 });
        }
        if (method === "GET" && url.includes("/git/ref/tags/")) {
          return new Response("{}", { status: tagExists ? 200 : 404 });
        }
        return new Response("unexpected", { status: 500 });
      }) as typeof fetch,
    });

    expect(calls).toContain("POST https://api.github.example/repos/octocat/cddm/git/refs");
    expect(tagExists).toBe(true);
  });

  it("should create a GitHub release and upload assets idempotently", async () => {
    const dir = join(tmpdir(), `cddm-gh-mirror-upload-${Date.now()}`);
    mkdirSync(dir, { recursive: true });
    const binPath = join(dir, "cddm-v4.15.1-x86_64-unknown-linux-gnu.tar.gz");
    writeFileSync(binPath, "archive-content");

    const requests: string[] = [];
    try {
      const outcome = await syncSingleReleaseToGitHub({
        giteaHost: "git.example.com",
        giteaRepo: "gt-dev/cddm",
        githubRepo: "octocat/cddm",
        githubToken: "gh-tok", // gitleaks:allow — unit test fixture
        tag: "v4.15.1",
        title: "Release v4.15.1",
        body: "Rich release notes",
        makeLatest: true,
        assetPaths: [binPath],
        ghApiBase: "https://api.github.example",
        ghUploadBase: "https://uploads.github.example",
        fetchFn: (async (input: string | URL | Request, init?: RequestInit) => {
          const url = String(input);
          const method = init?.method || "GET";
          requests.push(`${method} ${url}`);

          if (url.includes("/git/ref/tags/")) {
            return new Response(JSON.stringify({ ref: "refs/tags/v4.15.1" }), { status: 200 });
          }
          if (url.endsWith("/releases/tags/v4.15.1")) {
            return new Response("{}", { status: 404 });
          }
          if (method === "POST" && url.endsWith("/releases")) {
            return new Response(
              JSON.stringify({
                id: 99,
                tag_name: "v4.15.1",
                html_url: "https://github.com/octocat/cddm/releases/tag/v4.15.1",
                upload_url:
                  "https://uploads.github.example/repos/octocat/cddm/releases/99/assets{?name,label}",
              }),
              { status: 201 },
            );
          }
          if (url.includes("/releases/99/assets?per_page=100")) {
            return new Response("[]", { status: 200 });
          }
          if (method === "POST" && url.includes("/releases/99/assets?name=")) {
            return new Response(JSON.stringify({ id: 500 }), { status: 201 });
          }
          return new Response("unexpected", { status: 500 });
        }) as typeof fetch,
      });

      expect(outcome.created).toBe(true);
      expect(outcome.releaseId).toBe(99);
      expect(outcome.uploadedAssets).toEqual(["cddm-v4.15.1-x86_64-unknown-linux-gnu.tar.gz"]);
      expect(
        requests.some((r) =>
          r.startsWith(
            "POST https://uploads.github.example/repos/octocat/cddm/releases/99/assets?name=cddm-v4.15.1-x86_64-unknown-linux-gnu.tar.gz",
          ),
        ),
      ).toBe(true);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
