/**
 * Policy and suppression domain types for CDDM WebUI.
 */

import type { CloneType } from "./clone-types";

/**
 * A suppression rule parsed from .cddmignore or configured via WebUI.
 */
export interface SuppressionRule {
  pattern: string;
  comment?: string;
  min_tokens_override?: number;
  ignored_clone_types?: CloneType[];
}

/**
 * Inline suppression directive parsed from source comments.
 */
export interface SuppressionDirective {
  file_path: string;
  line_start: number;
  line_end: number;
  directive_type: string;
  reason?: string;
}

/**
 * Complete suppression configuration.
 */
export interface SuppressionConfig {
  rules: SuppressionRule[];
  ignore_tests: boolean;
  ignore_mocks: boolean;
  ignore_generated: boolean;
  raw_cddmignore?: string;
}

/**
 * Architectural policy violation severity.
 */
export type PolicySeverity = "Error" | "Warning" | "Info" | "error" | "warning" | "info";

/**
 * Architectural boundary rule.
 */
export interface BoundaryRule {
  name: string;
  description?: string;
  source: string;
  forbidden_targets: string[];
  severity: PolicySeverity;
}

/**
 * Zero duplication zone rule.
 */
export interface ZeroDuplicationRule {
  name: string;
  description?: string;
  pattern: string;
  severity: PolicySeverity;
}

/**
 * Clone token limit and cluster occurrence rule.
 */
export interface LimitRule {
  name: string;
  description?: string;
  pattern: string;
  max_tokens?: number;
  max_occurrences?: number;
  severity: PolicySeverity;
}

/**
 * Prohibited pattern rule for regex or Tree-sitter AST queries.
 */
export interface ProhibitedPatternRule {
  name: string;
  description?: string;
  pattern: string;
  pattern_type?: "regex" | "ast";
  include?: string[];
  exclude?: string[];
  severity: PolicySeverity;
  remediation?: string;
}

/**
 * Token and line budget rule constraining file tokens, total tokens, or file lines across glob patterns.
 */
export interface TokenBudgetRule {
  name: string;
  description?: string;
  pattern: string;
  patterns?: string[];
  exclude?: string[];
  max_file_tokens?: number;
  max_total_tokens?: number;
  max_file_lines?: number;
  ignore_tests?: boolean;
  ignore_mocks?: boolean;
  ignore_signatures?: boolean;
  include_ignored?: boolean;
  severity: PolicySeverity;
  remediation?: string;
}

/**
 * Line budget rule constraining maximum line count per file across glob patterns.
 */
export interface LineBudgetRule {
  name: string;
  description?: string;
  pattern: string;
  patterns?: string[];
  exclude?: string[];
  max_file_lines: number;
  ignore_tests?: boolean;
  ignore_mocks?: boolean;
  ignore_signatures?: boolean;
  include_ignored?: boolean;
  severity: PolicySeverity;
  remediation?: string;
}

/**
 * Forbidden file rule banning conflicting tooling or deprecated lockfiles.
 */
export interface ForbiddenFileRule {
  name: string;
  description?: string;
  pattern?: string;
  patterns?: string[];
  severity: PolicySeverity;
  remediation?: string;
}

/**
 * SSoT constant and version synchronization rule.
 */
export interface SyncRule {
  name: string;
  description?: string;
  source_file: string;
  source_key?: string;
  source_regex?: string;
  target_files?: string[];
  target_file?: string;
  target_key?: string;
  target_regex?: string;
  severity: PolicySeverity;
  remediation?: string;
}

/**
 * Route documentation completeness policy.
 */
export interface RouteDocsPolicy {
  name?: string;
  framework?: string;
  routes_dir: string;
  doc_file?: string;
  doc_files?: string[];
  ignore_routes?: string[];
  severity: PolicySeverity;
  remediation?: string;
}

/**
 * Repository-wide scan quality thresholds and detection toggles under `[scan]`.
 */
export interface ScanPolicy {
  max_duplication_pct?: number;
  min_dry_score?: number;
  detect_type3?: boolean;
  detect_type4?: boolean;
  ignore_tests?: boolean;
  ignore_mocks?: boolean;
  ignore_signatures?: boolean;
  ignore_signature_patterns?: string[];
  severity?: PolicySeverity;
  remediation?: string;
}

/**
 * Dead-code failure gate configuration under `[dead_code]`.
 */
export interface DeadCodePolicy {
  fail_on_findings?: boolean;
  max_items?: number;
  min_tokens?: number;
  static_only?: boolean;
  severity?: PolicySeverity;
  remediation?: string;
}

/**
 * Complete architectural policy configuration.
 */
export interface PolicyConfig {
  scan?: ScanPolicy;
  dead_code?: DeadCodePolicy;
  boundaries: BoundaryRule[];
  zero_duplication: ZeroDuplicationRule[];
  limits: LimitRule[];
  prohibited_patterns?: ProhibitedPatternRule[];
  zero_emojis?: boolean;
  token_budgets?: TokenBudgetRule[];
  line_budgets?: LineBudgetRule[];
  forbidden_files?: ForbiddenFileRule[];
  sync_rules?: SyncRule[];
  route_docs_sync?: RouteDocsPolicy;
  route_docs?: RouteDocsPolicy[];
  ignore_tests?: boolean;
  ignore_mocks?: boolean;
  ignore_signatures?: boolean;
  include_ignored?: boolean;
  raw_toml?: string;
}

/**
 * Architectural policy violation record.
 */
export interface PolicyViolation {
  rule_name: string;
  rule_type: string;
  severity: PolicySeverity;
  message: string;
  file_a: string;
  start_line_a: number;
  end_line_a: number;
  file_b?: string;
  start_line_b?: number;
  end_line_b?: number;
  cluster_id?: number;
  token_count: number;
  line_count?: number;
  max_lines?: number;
  snippet?: string;
  remediation?: string;
}

/**
 * Architectural policy evaluation result.
 */
export interface PolicyEvaluationResult {
  passed: boolean;
  total_violations: number;
  error_count: number;
  warning_count: number;
  info_count: number;
  violations: PolicyViolation[];
}
