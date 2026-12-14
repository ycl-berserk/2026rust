import { Check, ShieldWarning, X } from "@phosphor-icons/react";
import { useI18n } from "../lib/i18n";
import type { ShellPermissionRequest } from "../types/workspace";

interface SecurityToastProps {
  request: ShellPermissionRequest | null;
  onAllow: (id: string) => void;
  onDeny: (id: string) => void;
}

export function SecurityToast({ request, onAllow, onDeny }: SecurityToastProps) {
  const { t } = useI18n();
  if (!request) return null;

  return (
    <div role="alert" className="fixed left-1/2 top-16 z-50 -translate-x-1/2">
      <div className="hud-capsule flex h-10 items-center gap-2.5 border-amber-500/45 bg-amber-50/95 pl-3 pr-2 shadow-[0_0_24px_-4px_rgba(245,158,11,0.3)] dark:border-amber-400/45 dark:bg-[#1b160d]/92">
        <ShieldWarning size={16} weight="fill" className="text-amber-500 dark:text-amber-400" />
        <span className="text-[12px] text-amber-950 dark:text-amber-100">
          <strong style={{ color: request.requesterColor }}>
            {request.requesterName}
          </strong>{" "}
          {t.shellRequestText}{" "}
          <code className="font-mono-code text-[11px] text-amber-700 dark:text-amber-300/90">
            ({request.commandHint})
          </code>
        </span>

        <button
          type="button"
          onClick={() => onAllow(request.id)}
          className="inner-pill flex cursor-pointer items-center gap-1 border-emerald-500/45 bg-emerald-500/15 px-2.5 text-[11.5px] font-medium text-emerald-700 hover:bg-emerald-500/25 dark:border-emerald-400/50 dark:bg-emerald-500/20 dark:text-emerald-200"
        >
          <Check size={11} weight="bold" />
          <span>{t.allow}</span>
        </button>

        <button
          type="button"
          onClick={() => onDeny(request.id)}
          className="inner-pill flex cursor-pointer items-center gap-1 border-rose-500/40 bg-rose-500/12 px-2.5 text-[11.5px] font-medium text-rose-700 hover:bg-rose-500/20 dark:border-rose-400/40 dark:bg-rose-500/15 dark:text-rose-200"
        >
          <X size={11} weight="bold" />
          <span>{t.deny}</span>
        </button>
      </div>
    </div>
  );
}
