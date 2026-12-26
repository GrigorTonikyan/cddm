import {
  AppWindow,
  Code,
  Folder,
  GitBranch,
  Layers,
  Network,
  Play,
  RotateCcw,
  Shield,
  SlidersHorizontal,
  Sparkles,
  ChevronDown,
  ChevronUp,
  Cpu,
  AlertOctagon,
} from "lucide-react";
import React from "react";
import { useCDDMStore } from "../store/cddm-store";
import { SUPPORTED_EDITORS, SupportedEditor } from "../utils/ide-links";

export interface ScanConfigPanelProps {
  className?: string;
}

export const ScanConfigPanel: React.FC<ScanConfigPanelProps> = ({ className = "" }) => {
  const {
    config,
    setConfig,
    preferredEditor,
    setPreferredEditor,
    startScan,
    isScanning,
    resetScan,
    isScanConfigCollapsed,
    setIsScanConfigCollapsed,
  } = useCDDMStore();

  if (isScanConfigCollapsed) {
    return (
      <div
        className={`bg-slate-900/80 border border-slate-800/80 rounded-xl px-6 py-4 shadow-xl backdrop-blur-md flex flex-wrap items-center justify-between gap-4 ${className}`}
      >
        <div className="flex items-center gap-4">
          <div className="flex items-center gap-2 text-indigo-400 font-bold text-sm">
            <SlidersHorizontal className="w-4 h-4" />
            <span>Scan Configuration</span>
            <span className="text-[10px] font-mono px-2 py-0.5 rounded bg-slate-800 text-slate-400">
              Collapsed
            </span>
          </div>

          <div className="hidden sm:flex items-center gap-3 text-xs font-mono text-slate-300">
            <span className="text-slate-400">Target:</span>
            <span className="text-slate-100 font-semibold">{config?.directory || "."}</span>
            <span className="text-slate-600">|</span>
            <span className="text-slate-400">Tokens:</span>
            <span className="text-slate-100 font-semibold">{config?.min_tokens ?? 50}</span>
            <span className="text-slate-600">|</span>
            <span className="text-slate-400">Fail:</span>
            <span className="text-amber-300 font-semibold">{config?.fail_threshold ?? 5.0}%</span>
          </div>
        </div>

        <div className="flex items-center gap-3">
          <button
            type="button"
            onClick={() => void startScan()}
            disabled={isScanning}
            className="bg-indigo-600 hover:bg-indigo-500 text-white font-semibold py-1.5 px-4 rounded-lg text-xs transition-colors flex items-center gap-1.5 disabled:opacity-50"
          >
            <Play className="w-3.5 h-3.5 fill-current" />
            <span>{isScanning ? "Scanning..." : "Quick Scan"}</span>
          </button>

          <button
            type="button"
            onClick={() => setIsScanConfigCollapsed(false)}
            aria-label="Expand Scan Configuration"
            className="flex items-center gap-1 text-xs text-slate-400 hover:text-slate-200 bg-slate-800/80 hover:bg-slate-800 px-3 py-1.5 rounded-lg transition-colors"
          >
            <span>Expand</span>
            <ChevronDown className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    );
  }

  return (
    <div
      className={`bg-slate-900/80 border border-slate-800/80 rounded-xl p-6 shadow-xl backdrop-blur-md ${className}`}
    >
      <div className="flex items-center justify-between mb-6 border-b border-slate-800/80 pb-4">
        <div className="flex items-center gap-2 text-indigo-400 font-bold text-lg">
          <SlidersHorizontal className="w-5 h-5" />
          <span>Scan Configuration</span>
        </div>
        <div className="flex items-center gap-3">
          <span className="text-xs font-mono text-slate-400">CDDM Polyglot Engine</span>
          <button
            type="button"
            onClick={() => setIsScanConfigCollapsed(true)}
            aria-label="Collapse Scan Configuration"
            className="flex items-center gap-1 text-xs text-slate-400 hover:text-slate-200 bg-slate-800/60 hover:bg-slate-800 px-2.5 py-1 rounded-md transition-colors"
          >
            <span>Collapse</span>
            <ChevronUp className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
        {/* Directory Input */}
        <div>
          <label
            htmlFor="scan-target-directory"
            className="text-xs font-bold uppercase tracking-wider text-slate-300 mb-2 flex items-center gap-2"
          >
            <Folder className="w-4 h-4 text-indigo-400" />
            Target Repository Directory
          </label>
          <input
            id="scan-target-directory"
            name="target_directory"
            aria-label="Target Repository Directory"
            type="text"
            value={config?.directory ?? ""}
            onChange={(e) => setConfig({ directory: e.target.value })}
            className="w-full bg-slate-950 border border-slate-800 rounded-lg px-4 py-2.5 text-sm font-mono text-slate-100 focus:outline-none focus:border-indigo-500 transition-colors shadow-inner"
            placeholder="e.g. ./src or /path/to/repo"
          />
        </div>

        {/* Minimum Tokens Slider */}
        <div>
          <label
            htmlFor="scan-min-tokens"
            className="text-xs font-bold uppercase tracking-wider text-slate-300 mb-2 flex items-center justify-between"
          >
            <span className="flex items-center gap-2">
              <Code className="w-4 h-4 text-indigo-400" />
              Minimum Token Threshold
            </span>
            <span className="text-xs bg-indigo-950 text-indigo-300 border border-indigo-800/50 px-2.5 py-0.5 rounded font-mono font-bold">
              {config?.min_tokens ?? 50} tokens
            </span>
          </label>
          <input
            id="scan-min-tokens"
            name="min_tokens"
            aria-label="Minimum Token Threshold"
            type="range"
            min="10"
            max="200"
            step="5"
            value={config?.min_tokens ?? 50}
            onChange={(e) => setConfig({ min_tokens: Number(e.target.value) })}
            className="w-full h-2 bg-slate-950 rounded-lg appearance-none cursor-pointer accent-indigo-500 border border-slate-800"
          />
          <div className="flex justify-between text-[11px] font-mono text-slate-400 mt-1">
            <span>10 (Aggressive)</span>
            <span>50 (Recommended)</span>
            <span>200 (Strict)</span>
          </div>
        </div>

        {/* Fail Threshold Slider */}
        <div>
          <label
            htmlFor="scan-fail-threshold"
            className="text-xs font-bold uppercase tracking-wider text-slate-300 mb-2 flex items-center justify-between"
          >
            <span className="flex items-center gap-2">
              <AlertOctagon className="w-4 h-4 text-amber-400" />
              Fail Threshold (% Duplication)
            </span>
            <span className="text-xs bg-amber-950 text-amber-300 border border-amber-800/50 px-2.5 py-0.5 rounded font-mono font-bold">
              {config?.fail_threshold ?? 5.0}%
            </span>
          </label>
          <input
            id="scan-fail-threshold"
            name="fail_threshold"
            aria-label="Fail Threshold (% Duplication)"
            type="range"
            min="0.5"
            max="30"
            step="0.5"
            value={config?.fail_threshold ?? 5.0}
            onChange={(e) => setConfig({ fail_threshold: Number(e.target.value) })}
            className="w-full h-2 bg-slate-950 rounded-lg appearance-none cursor-pointer accent-amber-500 border border-slate-800"
          />
          <div className="flex justify-between text-[11px] font-mono text-slate-400 mt-1">
            <span>0.5% (Strict CI)</span>
            <span>5.0% (Standard)</span>
            <span>30.0% (Permissive)</span>
          </div>
        </div>

        {/* Worker Threads */}
        <div>
          <label
            htmlFor="scan-threads"
            className="text-xs font-bold uppercase tracking-wider text-slate-300 mb-2 flex items-center justify-between"
          >
            <span className="flex items-center gap-2">
              <Cpu className="w-4 h-4 text-indigo-400" />
              Worker Parallelism Threads
            </span>
            <span className="text-xs bg-indigo-950 text-indigo-300 border border-indigo-800/50 px-2.5 py-0.5 rounded font-mono font-bold">
              {config?.threads ?? 0} {config?.threads ? "threads" : "(Auto: all cores)"}
            </span>
          </label>
          <input
            id="scan-threads"
            name="threads"
            aria-label="Worker Parallelism Threads"
            type="number"
            min="0"
            max="64"
            value={config?.threads ?? 0}
            onChange={(e) => setConfig({ threads: Number(e.target.value) })}
            className="w-full bg-slate-950 border border-slate-800 rounded-lg px-4 py-2.5 text-sm font-mono text-slate-100 focus:outline-none focus:border-indigo-500 transition-colors shadow-inner"
            placeholder="0 for all CPU cores"
          />
        </div>

        {/* Ignore Patterns */}
        <div>
          <label
            htmlFor="scan-ignore-patterns"
            className="text-xs font-bold uppercase tracking-wider text-slate-300 mb-2 flex items-center gap-2"
          >
            <Shield className="w-4 h-4 text-indigo-400" />
            Ignore Patterns (comma-separated)
          </label>
          <input
            id="scan-ignore-patterns"
            name="ignore_patterns"
            aria-label="Ignore Patterns"
            type="text"
            value={config?.ignore_patterns ? config.ignore_patterns.join(", ") : ""}
            onChange={(e) =>
              setConfig({
                ignore_patterns: e.target.value
                  .split(",")
                  .map((s) => s.trim())
                  .filter(Boolean),
              })
            }
            className="w-full bg-slate-950 border border-slate-800 rounded-lg px-4 py-2.5 text-sm font-mono text-slate-100 focus:outline-none focus:border-indigo-500 transition-colors shadow-inner"
            placeholder="node_modules, target, .git, dist"
          />
        </div>

        {/* Preferred IDE Editor Deeplinks */}
        <div>
          <label
            htmlFor="scan-preferred-editor"
            className="text-xs font-bold uppercase tracking-wider text-slate-300 mb-2 flex items-center gap-2"
          >
            <AppWindow className="w-4 h-4 text-indigo-400" />
            Preferred IDE Deeplink Target
          </label>
          <select
            id="scan-preferred-editor"
            name="preferred_editor"
            aria-label="Preferred IDE Deeplink Target"
            value={preferredEditor}
            onChange={(e) => setPreferredEditor(e.target.value as SupportedEditor)}
            className="w-full bg-slate-950 border border-slate-800 rounded-lg px-4 py-2.5 text-sm font-mono text-slate-100 focus:outline-none focus:border-indigo-500 transition-colors shadow-inner cursor-pointer"
          >
            {SUPPORTED_EDITORS.map((editor) => (
              <option key={editor.id} value={editor.id}>
                {editor.name} ({editor.scheme}://)
              </option>
            ))}
          </select>
        </div>

        {/* Checkbox Toggles */}
        <div className="flex flex-wrap items-center gap-6 pt-2 md:col-span-2">
          <label
            htmlFor="scan-toggle-type2"
            className="flex items-center gap-2 text-xs font-medium text-slate-300 cursor-pointer select-none"
          >
            <input
              id="scan-toggle-type2"
              name="detect_type2"
              aria-label="Type-2 Renamed Clones"
              type="checkbox"
              checked={config?.detect_type2 ?? true}
              onChange={(e) => setConfig({ detect_type2: e.target.checked })}
              className="w-4 h-4 rounded border-slate-700 bg-slate-950 text-indigo-500 focus:ring-indigo-500 focus:ring-offset-slate-900"
            />
            <span>Type-2 (Renamed Clones)</span>
          </label>

          <label
            htmlFor="scan-toggle-type3"
            className="flex items-center gap-2 text-xs font-medium text-slate-300 cursor-pointer select-none"
          >
            <input
              id="scan-toggle-type3"
              name="detect_type3"
              aria-label="Type-3 Near-Miss Clones"
              type="checkbox"
              checked={config?.detect_type3 ?? true}
              onChange={(e) => setConfig({ detect_type3: e.target.checked })}
              className="w-4 h-4 rounded border-slate-700 bg-slate-950 text-indigo-500 focus:ring-indigo-500 focus:ring-offset-slate-900"
            />
            <span className="flex items-center gap-1 text-amber-300">
              <Layers className="w-3.5 h-3.5 text-amber-400" />
              Type-3 (Near-Miss Clones)
            </span>
          </label>

          <label
            htmlFor="scan-toggle-type4"
            className="flex items-center gap-2 text-xs font-medium text-slate-300 cursor-pointer select-none"
          >
            <input
              id="scan-toggle-type4"
              name="detect_type4"
              aria-label="Type-4 Semantic Clones"
              type="checkbox"
              checked={config?.detect_type4 ?? false}
              onChange={(e) => setConfig({ detect_type4: e.target.checked })}
              className="w-4 h-4 rounded border-slate-700 bg-slate-950 text-indigo-500 focus:ring-indigo-500 focus:ring-offset-slate-900"
            />
            <span className="flex items-center gap-1 text-cyan-300">
              <Network className="w-3.5 h-3.5 text-cyan-400" />
              Type-4 (Semantic Clones)
            </span>
          </label>

          <label
            htmlFor="scan-toggle-intrafile"
            className="flex items-center gap-2 text-xs font-medium text-slate-300 cursor-pointer select-none"
          >
            <input
              id="scan-toggle-intrafile"
              name="scan_self"
              aria-label="Intra-file Duplication"
              type="checkbox"
              checked={config?.scan_self ?? true}
              onChange={(e) => setConfig({ scan_self: e.target.checked })}
              className="w-4 h-4 rounded border-slate-700 bg-slate-950 text-indigo-500 focus:ring-indigo-500 focus:ring-offset-slate-900"
            />
            <span>Intra-file Duplication</span>
          </label>

          <label
            htmlFor="scan-toggle-gitblame"
            className="flex items-center gap-2 text-xs font-medium text-slate-300 cursor-pointer select-none"
          >
            <input
              id="scan-toggle-gitblame"
              name="enable_git_blame"
              aria-label="Git Blame Authors"
              type="checkbox"
              checked={config?.enable_git_blame ?? false}
              onChange={(e) => setConfig({ enable_git_blame: e.target.checked })}
              className="w-4 h-4 rounded border-slate-700 bg-slate-950 text-indigo-500 focus:ring-indigo-500 focus:ring-offset-slate-900"
            />
            <span className="flex items-center gap-1">
              <GitBranch className="w-3.5 h-3.5 text-indigo-400" />
              Git Blame (Authors)
            </span>
          </label>

          <label
            htmlFor="scan-toggle-crosslanguage"
            className="flex items-center gap-2 text-xs font-medium text-slate-300 cursor-pointer select-none"
          >
            <input
              id="scan-toggle-crosslanguage"
              name="cross_language"
              aria-label="Cross-Language Polyglot Clones"
              type="checkbox"
              checked={config?.cross_language ?? false}
              onChange={(e) => setConfig({ cross_language: e.target.checked })}
              className="w-4 h-4 rounded border-slate-700 bg-slate-950 text-indigo-500 focus:ring-indigo-500 focus:ring-offset-slate-900"
            />
            <span className="flex items-center gap-1 text-purple-300">
              <Sparkles className="w-3.5 h-3.5 text-purple-400" />
              Cross-Language (Polyglot)
            </span>
          </label>

          <label
            htmlFor="scan-toggle-signatures"
            className="flex items-center gap-2 text-xs font-medium text-slate-300 cursor-pointer select-none"
          >
            <input
              id="scan-toggle-signatures"
              name="ignore_signatures"
              aria-label="Ignore Type Signatures"
              type="checkbox"
              checked={config?.ignore_signatures ?? true}
              onChange={(e) => setConfig({ ignore_signatures: e.target.checked })}
              className="w-4 h-4 rounded border-slate-700 bg-slate-950 text-indigo-500 focus:ring-indigo-500 focus:ring-offset-slate-900"
            />
            <span>Ignore Type Signatures</span>
          </label>
        </div>
      </div>

      {/* Action Buttons */}
      <div className="flex items-center gap-4 mt-6 pt-4 border-t border-slate-800/80">
        <button
          type="button"
          onClick={() => void startScan?.()}
          disabled={isScanning}
          className="flex-1 bg-linear-to-r from-indigo-600 via-indigo-500 to-purple-600 hover:from-indigo-500 hover:to-purple-500 text-white font-semibold py-3 px-6 rounded-lg transition-all shadow-lg flex items-center justify-center gap-2 disabled:opacity-50 active:scale-[0.99] cursor-pointer"
        >
          <Play className="w-4 h-4 fill-current" />
          <span>{isScanning ? "Scanning Codebase..." : "Run Duplicate Analysis"}</span>
        </button>

        <button
          type="button"
          onClick={resetScan}
          disabled={isScanning}
          className="bg-slate-950 border border-slate-800 hover:bg-slate-800 text-slate-300 font-medium py-3 px-5 rounded-lg transition-colors flex items-center gap-2 disabled:opacity-50 cursor-pointer"
        >
          <RotateCcw className="w-4 h-4" />
          <span>Reset</span>
        </button>
      </div>
    </div>
  );
};
