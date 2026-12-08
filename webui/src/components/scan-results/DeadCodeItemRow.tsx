import { ExternalLink, FileCode2 } from "lucide-react";
import React from "react";
import type { DeadCodeItem } from "../../types/dead-code-types";
import { getEditorDisplayName, getIdeDeeplink, type SupportedEditor } from "../../utils/ide-links";
import { parsePath } from "../../utils/path-utils";

export interface DeadCodeItemRowProps {
  item: DeadCodeItem;
  isSelected: boolean;
  preferredEditor: SupportedEditor;
  onToggle: (id: number) => void;
}

export const DeadCodeItemRow: React.FC<DeadCodeItemRowProps> = ({
  item,
  isSelected,
  preferredEditor,
  onToggle,
}) => {
  const parsed = parsePath(item.file_path);
  const ideLink = getIdeDeeplink(parsed.fullNormalized, item.line_start, preferredEditor);

  const kindBadge =
    item.kind === "unreferenced_function"
      ? "bg-amber-950/80 text-amber-300 border-amber-800/50"
      : item.kind === "unreachable_block"
        ? "bg-rose-950/80 text-rose-300 border-rose-800/50"
        : "bg-purple-950/80 text-purple-300 border-purple-800/50";

  return (
    <div
      onClick={() => onToggle(item.id)}
      className={`p-3.5 rounded-xl border transition-all cursor-pointer flex flex-col md:flex-row md:items-center justify-between gap-3 ${
        isSelected
          ? "bg-slate-900 border-indigo-500/80 shadow-md shadow-indigo-950/20"
          : "bg-slate-900/70 border-slate-800/80 hover:border-slate-700 hover:bg-slate-900/90"
      }`}
    >
      <div className="flex items-start md:items-center gap-3 min-w-0 flex-1">
        <input
          type="checkbox"
          checked={isSelected}
          onChange={() => onToggle(item.id)}
          onClick={(e) => e.stopPropagation()}
          className="mt-1 md:mt-0 rounded border-slate-700 bg-slate-950 text-indigo-600 focus:ring-indigo-500 cursor-pointer"
        />
        <div className="min-w-0 flex-1 space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <span
              className={`text-[10px] font-mono px-2 py-0.5 rounded border uppercase font-bold ${kindBadge}`}
            >
              {item.kind.replace("_", " ")}
            </span>
            <code className="text-xs font-mono font-bold text-slate-100 truncate">
              {item.symbol_name}
            </code>
            {item.package_name && (
              <span className="text-[10px] font-mono px-1.5 py-0.2 bg-slate-800 text-slate-400 rounded">
                {item.package_name}
              </span>
            )}
            {item.is_exported && (
              <span className="text-[10px] font-mono px-1.5 py-0.2 bg-blue-950/70 text-blue-300 border border-blue-800/40 rounded">
                Exported
              </span>
            )}
            {item.cross_package_callers && item.cross_package_callers.length > 0 && (
              <span className="text-[10px] font-mono px-1.5 py-0.2 bg-slate-800 text-slate-400 rounded">
                {item.cross_package_callers.length} callers
              </span>
            )}
            <span className="text-[10px] font-mono px-1.5 py-0.2 bg-emerald-950/70 text-emerald-300 border border-emerald-800/40 rounded">
              +{item.estimated_lines_saved} LOC
            </span>
          </div>

          <div className="flex items-center gap-2 text-xs font-mono text-slate-400 min-w-0">
            <FileCode2 className="w-3.5 h-3.5 text-indigo-400 shrink-0" />
            <span className="truncate" title={parsed.fullNormalized}>
              {item.file_path}:{item.line_start}-{item.line_end}
            </span>
            <a
              href={ideLink}
              onClick={(e) => e.stopPropagation()}
              title={`Open in ${getEditorDisplayName(preferredEditor)} at line ${item.line_start}`}
              className="p-1 text-slate-500 hover:text-indigo-300 hover:bg-slate-800 rounded transition-colors"
            >
              <ExternalLink className="w-3 h-3" />
            </a>
          </div>

          <p className="text-xs text-slate-400 font-mono">{item.reason}</p>
        </div>
      </div>
    </div>
  );
};
