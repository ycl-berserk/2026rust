import { Check, ShieldWarning, X } from "@phosphor-icons/react";
import type { ShellPermissionRequest } from "../types/workspace";

interface SecurityToastProps {
  request: ShellPermissionRequest | null;
  onAllow: (id: string) => void;
  onDeny: (id: string) => void;
}

/**
 * Mirrors tcanvas-net's `ShellPermissionRequest` security gate in unified glass capsule style.
 */
export function SecurityToast({ request, onAllow, onDeny }: SecurityToastProps) {
  if (!request) return null;

  return (
    <div
      role="alert"
      className="fixed left-1/2 top-16 z-50 -translate-x-1/2"
    >
      <div className="hud-capsule flex h-10 items-center gap-2.5 border-amber-400/45 bg-[#1b160d]/92 pl-3 pr-2 shadow-[0_0_28px_-4px_rgba(245,158,11,0.35)]">
        <ShieldWarning size={16} weight="fill" className="text-amber-400" />
        <span className="text-[12px] text-amber-100">
          <strong style={{ color: request.requesterColor }}>
            {request.requesterName}
          </strong>{" "}
          requests a shared shell on your machine{" "}
          <code className="font-mono-code text-[11px] text-amber-300/90">
            ({request.commandHint})
          </code>
        </span>

        <button
          type="button"
          onClick={() => onAllow(request.id)}
          className="inner-pill flex cursor-pointer items-center gap-1 border-emerald-400/50 bg-emerald-500/20 px-2.5 text-[11.5px] font-medium text-emerald-200 hover:bg-emerald-500/30"
        >
          <Check size={11} weight="bold" />
          <span>Allow</span>
        </button>

        <button
          type="button"
          onClick={() => onDeny(request.id)}
          className="inner-pill flex cursor-pointer items-center gap-1 border-rose-400/40 bg-rose-500/15 px-2.5 text-[11.5px] font-medium text-rose-200 hover:bg-rose-500/25"
        >
          <X size={11} weight="bold" />
          <span>Deny</span>
        </button>
      </div>
    </div>
  );
}
