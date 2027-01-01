import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "bun:test";

const ROOT = resolve(import.meta.dir, "../..");

function readRepoFile(relPath: string): string {
  return readFileSync(join(ROOT, relPath), "utf-8");
}

describe("CI/CD & Container Governance Invariants", () => {
  it("keeps ci.yaml PR-gated without redundant main push triggers", () => {
    const ciYaml = readRepoFile(".gitea/workflows/ci.yaml");
    expect(ciYaml).toContain("pull_request:");
    expect(ciYaml).not.toMatch(/^on:\r?\n\s+push:/m);
    expect(ciYaml).toContain("self:gt-dev/actions/gitleaks-scan@v1");
    expect(ciYaml).toContain("self:gt-dev/actions/setup-toolchains@v1");
    expect(ciYaml).toContain("self:gt-dev/actions/verify-issue-checklists@v1");
    expect(ciYaml).not.toContain("bun-node-alpine-ci");
    expect(ciYaml).toContain('sccache: "true"');
    expect(ciYaml).toContain("tests/e2e/test-results/");
    expect(ciYaml).toContain("tests/e2e/playwright-report/");
    expect(ciYaml).toContain('PLAYWRIGHT_HTML_REPORT: "true"');
    expect(ciYaml).toContain("playwright-runner:v");
    expect(ciYaml).toContain("rust-build:");
    expect(ciYaml).toContain("rust-ci:");
    expect(ciYaml).toContain("scripts/check-supply-chain.ts");
  });

  it("isolates main auto-tagging into auto-tag-release.yaml and configures Renovate", () => {
    expect(existsSync(join(ROOT, ".gitea/workflows/auto-tag-release.yaml"))).toBeTrue();
    const autoTag = readRepoFile(".gitea/workflows/auto-tag-release.yaml");
    expect(autoTag).toContain("push:");
    expect(autoTag).toContain("branches: [main]");
    expect(autoTag).toContain("TARGET_SHA: ${{ github.sha }}");
    expect(autoTag).toContain("RELEASE_SIGNING_KEY: ${{ secrets.RELEASE_SIGNING_KEY");
    expect(autoTag).toContain("scripts/publish-release.ts");

    expect(existsSync(join(ROOT, ".gitea/workflows/renovate.yaml"))).toBeTrue();
    const renovateYaml = readRepoFile(".gitea/workflows/renovate.yaml");
    expect(renovateYaml).toContain("schedule:");
    expect(renovateYaml).toContain("bun scripts/run-renovate.ts");
    expect(renovateYaml).toContain('rust: "true"');
    expect(renovateYaml).toContain('rust-toolchain: "nightly"');
    expect(renovateYaml).toContain("REGISTRY_TOKEN:");
    expect(renovateYaml).not.toContain("npx");
    expect(renovateYaml).toContain("secrets.GH_MIRROR_TOKEN");
    expect(renovateYaml).not.toContain('node: "true"');

    expect(existsSync(join(ROOT, "scripts/run-renovate.ts"))).toBeTrue();
    const runRenovateSrc = readRepoFile("scripts/run-renovate.ts");
    expect(runRenovateSrc).toContain("RENOVATE_HOST_RULES");
    expect(runRenovateSrc).toContain('"bunx", "renovate"');

    const renovateJson = readRepoFile("renovate.json");
    expect(renovateJson).toContain('":semanticCommitTypeAll(chore)"');
    expect(renovateJson).toContain('"semanticCommitType": "chore"');
    expect(renovateJson).toContain('"@cddm/linux-x64"');
    expect(renovateJson).toContain('"@cddm/win32-x64"');
    expect(renovateJson).toContain('"/^self:/"');
    const parsedRenovate = JSON.parse(renovateJson) as {
      packageRules?: Array<{
        matchManagers?: string[];
        matchPackageNames?: string[];
        matchUpdateTypes?: string[];
        matchCurrentVersion?: string;
        groupName?: string;
        enabled?: boolean;
      }>;
    };
    expect(
      parsedRenovate.packageRules?.some(
        (rule) =>
          rule.matchManagers?.includes("github-actions") &&
          rule.matchPackageNames?.includes("/^self:/") &&
          rule.enabled === false,
      ),
    ).toBeTrue();
    expect(
      parsedRenovate.packageRules?.some(
        (rule) =>
          rule.matchManagers?.includes("cargo") &&
          rule.matchCurrentVersion === "!/^0\\./" &&
          rule.groupName === "rust-cargo-dependencies",
      ),
    ).toBeTrue();
    expect(
      parsedRenovate.packageRules?.some(
        (rule) =>
          rule.matchManagers?.includes("cargo") &&
          rule.matchCurrentVersion === "/^0\\./" &&
          rule.matchUpdateTypes?.includes("patch") &&
          !rule.matchUpdateTypes?.includes("minor") &&
          rule.groupName === "rust-cargo-dependencies",
      ),
    ).toBeTrue();
  });

  it("hardens release.yaml without setup-buildx-action or hardcoded host fallbacks", () => {
    const releaseYaml = readRepoFile(".gitea/workflows/release.yaml");
    expect(releaseYaml).not.toContain("setup-buildx-action");
    expect(releaseYaml).not.toContain("docker:dind");
    expect(releaseYaml).not.toContain("|| 'git.gt-web-dev.com'");
    expect(releaseYaml).toContain("self:gt-dev/actions/docker-build-push@v1");
    expect(releaseYaml).toContain("self:gt-dev/actions/publish-release@");
    expect(releaseYaml).not.toContain("Ensure Release Tag Exists on GitHub Push Mirror");
    expect(releaseYaml).not.toContain("gt-dev/actions#77");
    expect(releaseYaml).toContain('mirror-github: "true"');
    expect(releaseYaml).toContain("GH_MIRROR_TOKEN");
    expect(releaseYaml).toContain("publish-npm:");
    expect(releaseYaml).toContain("scripts/publish-npm.ts --registry gitea");
    expect(releaseYaml).toContain("HOMEBREW_TAP_DEPLOY_KEY");
    expect(releaseYaml).toContain("SCOOP_BUCKET_DEPLOY_KEY");
    expect(releaseYaml).toContain("WINGET_DEPLOY_KEY");
    expect(releaseYaml).toContain(
      "GITEA_TOKEN: ${{ secrets.RELEASE_BOT_TOKEN || secrets.REGISTRY_TOKEN || secrets.GITEA_TOKEN || secrets.GITHUB_TOKEN }}",
    );
    expect(releaseYaml).not.toContain("cache-mode: registry");
    expect(releaseYaml).toContain("cache-mode: inline");
    expect(releaseYaml).not.toContain("CARGO_BUILD_JOBS: 4");
    expect(releaseYaml).toContain('sccache: "true"');
    expect(releaseYaml).toContain("timeout-minutes:");
    expect(releaseYaml).toContain("build-webui:");
    expect(releaseYaml).toContain("force-unsafe-io");
    expect(releaseYaml).toContain("~/.cache/cargo-xwin");
    expect(releaseYaml).not.toContain('node: "true"');

    const ghReleaseYml = readRepoFile(".github/workflows/release.yml");
    expect(ghReleaseYml).toContain("id-token: write");
    expect(ghReleaseYml).toContain("scripts/publish-npm.ts --registry npmjs --provenance");
    expect(ghReleaseYml).toContain(
      "rust-lang/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1.0.6",
    );
    expect(ghReleaseYml).toContain('node-version: "26"');
    expect(ghReleaseYml).not.toContain('node-version: "22"');

    const rootPkg = JSON.parse(readRepoFile("package.json")) as {
      devEngines?: { packageManager?: { version?: string } };
    };
    const webuiPkg = JSON.parse(readRepoFile("webui/package.json")) as {
      devEngines?: { packageManager?: { version?: string } };
    };
    const e2ePkg = JSON.parse(readRepoFile("tests/e2e/package.json")) as {
      devEngines?: { packageManager?: { version?: string } };
    };
    expect(webuiPkg.devEngines?.packageManager?.version).toBe(
      rootPkg.devEngines?.packageManager?.version,
    );
    expect(e2ePkg.devEngines?.packageManager?.version).toBe(
      rootPkg.devEngines?.packageManager?.version,
    );
  });

  it("pins Dockerfile base images to sha256 digests and includes .dockerignore", () => {
    expect(existsSync(join(ROOT, ".dockerignore"))).toBeTrue();
    const dockerignore = readRepoFile(".dockerignore");
    expect(dockerignore).toContain(".git");
    expect(dockerignore).toContain("target");
    expect(dockerignore).toContain("node_modules");

    const dockerfile = readRepoFile("Dockerfile");
    expect(dockerfile.startsWith("# syntax=docker/dockerfile:1")).toBeTrue();
    expect(dockerfile).not.toMatch(/^FROM\s+[^\s]+:latest/m);
    expect(dockerfile).toContain("@sha256:");
    expect(dockerfile).toContain("--mount=type=cache");
    expect(dockerfile).toContain("force-unsafe-io");
    expect(dockerfile).toContain("HEALTHCHECK");

    expect(existsSync(join(ROOT, "Dockerfile.release"))).toBeTrue();
    const dockerfileRelease = readRepoFile("Dockerfile.release");
    expect(dockerfileRelease.startsWith("# syntax=docker/dockerfile:1")).toBeTrue();
    expect(dockerfileRelease).not.toMatch(/^FROM\s+[^\s]+:latest/m);
    expect(dockerfileRelease).toContain("@sha256:");
    expect(dockerfileRelease).toContain("--mount=type=cache");
    expect(dockerfileRelease).toContain("force-unsafe-io");
    expect(dockerfileRelease).toContain("HEALTHCHECK");
    expect(dockerfileRelease).toContain("/usr/local/bin/cddm --version");

    const releaseYaml = readRepoFile(".gitea/workflows/release.yaml");
    expect(releaseYaml).toContain("needs: [build-binaries]");
    expect(releaseYaml).toMatch(
      /publish-container:[\s\S]*?needs:\s*\[build-binaries\][\s\S]*?runs-on:\s*ubuntu-latest-12-cores/,
    );
    expect(releaseYaml).toContain("name: cddm-linux-amd64-archive");
    expect(releaseYaml).toContain("context: ./dist-container");
    expect(releaseYaml).toContain("file: ./Dockerfile.release");
  });
});
