import { useEffect, useLayoutEffect, useRef, useState } from "react";
import {
  Browser,
  Check,
  Copy,
  Desktop,
  PencilSimple,
  ShieldCheck,
  X,
} from "@phosphor-icons/react";
import { useI18n } from "../lib/i18n";
import { copyTextSafe, roomArgs } from "../lib/platform";
import type { RoomInfo } from "../types/workspace";

function isValidLanHost(host: string): boolean {
  const trimmed = host.trim();
  if (!trimmed) return false;
  if (/^(?!127\.|0\.)(?:\d{1,3}\.){3}\d{1,3}$/.test(trimmed)) {
    return trimmed
      .split(".")
      .every((part) => Number(part) <= 255 && String(Number(part)) === part);
  }
  return /^[a-zA-Z0-9.-]+$/.test(trimmed) && !/^(localhost|127\.|0\.)/.test(trimmed);
}

function resolveDefaultInviteHost(room: RoomInfo): string {
  if (typeof window !== "undefined") {
    const pageHost = window.location.hostname;
    if (
      pageHost &&
      !/^(localhost|127\.|0\.0\.0\.0$|::1$|\[::1\]$|::$|\[::\]$)/.test(pageHost)
    ) {
      return pageHost;
    }
  }
  if (room.webBind && room.webBind !== "0.0.0.0" && room.webBind !== "::") {
    return room.webBind;
  }
  return room.lanIp;
}

function CopyField({
  label,
  value,
  action,
}: {
  label: string;
  value: string;
  action?: React.ReactNode;
}) {
  const { t } = useI18n();
  const [result, setResult] = useState<boolean | null>(null);

  useEffect(() => {
    if (result === null) return;
    const timer = window.setTimeout(() => setResult(null), 2000);
    return () => window.clearTimeout(timer);
  }, [result]);

  return (
    <div>
      <div className="mb-1.5 flex items-center justify-between gap-2">
        <span className="text-[11.5px] font-medium text-slate-500 dark:text-slate-400">
          {label}
        </span>
        {action}
      </div>
      <div className="flex items-center gap-2 rounded-xl border border-slate-900/10 bg-slate-100/80 py-1.5 pr-1.5 pl-3 dark:border-white/10 dark:bg-black/30">
        <code className="font-mono-code min-w-0 flex-1 break-words text-[12px] leading-5 text-slate-800 select-all dark:text-slate-100">
          {value}
        </code>
        <button
          type="button"
          aria-label={t.copyAria(label)}
          onClick={async () => setResult(await copyTextSafe(value))}
          className="flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-lg bg-teal-600/12 px-2.5 text-[11.5px] font-medium text-teal-700 transition-colors hover:bg-teal-600/20 dark:bg-teal-400/12 dark:text-teal-200 dark:hover:bg-teal-400/22"
        >
          {result ? <Check size={13} weight="bold" /> : <Copy size={13} />}
          <span>{result ? t.copied : t.copy}</span>
        </button>
      </div>
      {result === false && (
        <p role="status" className="mt-1 text-[11px] text-amber-600 dark:text-amber-300">
          {t.copyFailed}
        </p>
      )}
      {result && <span role="status" className="sr-only">{t.copiedAria(label)}</span>}
    </div>
  );
}

function BrowserInvite({ room }: { room: RoomInfo }) {
  const { t } = useI18n();
  const { webBind, webPort, isGuest } = room;
  const localOnly = !webBind || !webPort || /^(127\.|localhost$|::1$)/.test(webBind);
  const detectedHost = resolveDefaultInviteHost(room);
  const [editingHost, setEditingHost] = useState(false);
  const [customHost, setCustomHost] = useState("");

  const activeHost = (customHost.trim() || detectedHost).trim();
  const valid = isValidLanHost(activeHost);
  const url = `http://${activeHost}:${webPort}/?guest=1`;

  if (localOnly) {
    return (
      <div className="rounded-xl border border-slate-900/10 bg-slate-100/70 p-3 text-[12.5px] text-slate-600 dark:border-white/10 dark:bg-white/[0.03] dark:text-slate-300">
        {isGuest ? t.browserLocalOnlyGuest : t.browserLocalOnlyHost}
      </div>
    );
  }

  return (
    <div className="space-y-3">
      {editingHost ? (
        <div className="space-y-1.5">
          <div className="flex items-center justify-between">
            <span className="text-[11.5px] font-medium text-slate-500 dark:text-slate-400">
              {t.customHost}
            </span>
            <button
              type="button"
              onClick={() => setEditingHost(false)}
              className="cursor-pointer text-[11px] font-medium text-teal-700 hover:underline dark:text-teal-300"
            >
              {t.customHostDone}
            </button>
          </div>
          <input
            autoFocus
            value={customHost}
            onChange={(e) => setCustomHost(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") setEditingHost(false);
            }}
            placeholder={detectedHost || t.customHostPlaceholder}
            className="font-mono-code h-9 w-full rounded-xl border border-slate-900/12 bg-slate-100/80 px-3 text-[12px] text-slate-900 outline-none focus:border-teal-500 dark:border-white/12 dark:bg-black/30 dark:text-slate-100 dark:focus:border-teal-400"
          />
        </div>
      ) : null}

      {valid ? (
        <CopyField
          key={url}
          label={t.inviteLink}
          value={url}
          action={
            !editingHost ? (
              <button
                type="button"
                onClick={() => setEditingHost(true)}
                className="flex cursor-pointer items-center gap-1 text-[11px] text-slate-500 transition-colors hover:text-teal-700 dark:text-slate-400 dark:hover:text-teal-300"
              >
                <PencilSimple size={11} />
                <span>{t.customHost}</span>
              </button>
            ) : undefined
          }
        />
      ) : (
        <div className="flex items-center justify-between gap-2">
          <p role="status" className="text-[12px] text-amber-600 dark:text-amber-300">
            {t.invalidIpHint}
          </p>
          {!editingHost && (
            <button
              type="button"
              onClick={() => setEditingHost(true)}
              className="flex shrink-0 cursor-pointer items-center gap-1 text-[11px] text-slate-500 transition-colors hover:text-teal-700 dark:text-slate-400 dark:hover:text-teal-300"
            >
              <PencilSimple size={11} />
              <span>{t.customHost}</span>
            </button>
          )}
        </div>
      )}

      <p className="flex items-center gap-1.5 text-[11.5px] text-slate-500 dark:text-slate-400">
        <ShieldCheck size={14} className="shrink-0 text-teal-600 dark:text-teal-400" />
        <span>{t.browserTrustHint}</span>
      </p>
    </div>
  );
}

function AppInvite({ room }: { room: RoomInfo }) {
  const { t } = useI18n();
  const args = roomArgs(room.token);
  const showDirectP2p = room.tcpPort > 0 && isValidLanHost(room.lanIp);

  return (
    <div className="space-y-3">
      <CopyField label={t.roomToken} value={room.token} />

      {args ? (
        <CopyField
          label={t.joinCommand}
          value={`cargo run -p tcanvas-desktop -- ${args}`}
        />
      ) : (
        <p className="text-[11.5px] text-amber-600 dark:text-amber-300">
          {t.tokenSpecialCharNote}
        </p>
      )}

      {showDirectP2p && (
        <CopyField
          label={t.directP2pAddr}
          value={`${room.lanIp}:${room.tcpPort}`}
        />
      )}
    </div>
  );
}

export function InviteDialog({
  room,
  onClose,
}: {
  room: RoomInfo;
  onClose: () => void;
}) {
  const { t } = useI18n();
  const dialog = useRef<HTMLDialogElement>(null);
  const [tab, setTab] = useState<"browser" | "app">("browser");

  useLayoutEffect(() => {
    const modal = dialog.current!;
    modal.showModal();
    return () => modal.close();
  }, []);

  return (
    <dialog
      ref={dialog}
      aria-labelledby="invite-title"
      data-allow-native-scroll="true"
      onCancel={onClose}
      onClick={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
      onKeyDown={(event) => event.stopPropagation()}
      onPaste={(event) => event.stopPropagation()}
      className="pointer-events-auto tcanvas-scroll m-auto max-h-[88dvh] w-[min(410px,92vw)] touch-pan-y overflow-y-auto rounded-2xl border border-slate-900/10 bg-white p-0 text-[13px] text-slate-700 shadow-2xl backdrop:bg-black/45 backdrop:backdrop-blur-xs dark:border-white/10 dark:bg-[#11151e] dark:text-slate-300 dark:backdrop:bg-black/60"
    >
      <div className="space-y-4 p-5">
        <div className="flex items-center justify-between">
          <h2
            id="invite-title"
            className="text-[15px] font-semibold tracking-tight text-slate-900 dark:text-slate-50"
          >
            {t.inviteTitle}
          </h2>
          <button
            type="button"
            aria-label={t.closeInvite}
            onClick={onClose}
            className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full text-slate-500 transition-colors hover:bg-slate-900/8 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-white/10 dark:hover:text-slate-100"
          >
            <X size={15} />
          </button>
        </div>

        {room.isRustConnected ? (
          <>
            <div className="grid grid-cols-2 gap-1 rounded-xl bg-slate-100 p-1 dark:bg-black/30">
              <button
                type="button"
                aria-pressed={tab === "browser"}
                onClick={() => setTab("browser")}
                className="flex h-8 cursor-pointer items-center justify-center gap-1.5 rounded-lg text-[12px] font-medium text-slate-500 transition-colors hover:text-slate-900 aria-pressed:bg-white aria-pressed:text-teal-700 aria-pressed:shadow-xs dark:text-slate-400 dark:hover:text-slate-100 dark:aria-pressed:bg-teal-400/15 dark:aria-pressed:text-teal-200 dark:aria-pressed:shadow-none"
              >
                <Browser size={14} />
                <span>{t.inviteTabBrowser}</span>
              </button>
              <button
                type="button"
                aria-pressed={tab === "app"}
                onClick={() => setTab("app")}
                className="flex h-8 cursor-pointer items-center justify-center gap-1.5 rounded-lg text-[12px] font-medium text-slate-500 transition-colors hover:text-slate-900 aria-pressed:bg-white aria-pressed:text-teal-700 aria-pressed:shadow-xs dark:text-slate-400 dark:hover:text-slate-100 dark:aria-pressed:bg-teal-400/15 dark:aria-pressed:text-teal-200 dark:aria-pressed:shadow-none"
              >
                <Desktop size={14} />
                <span>{t.inviteTabApp}</span>
              </button>
            </div>

            {tab === "browser" ? (
              <BrowserInvite room={room} />
            ) : (
              <AppInvite room={room} />
            )}
          </>
        ) : (
          <p role="status" className="text-[12.5px] text-slate-500 dark:text-slate-400">
            {t.serviceDisconnected}
          </p>
        )}
      </div>
    </dialog>
  );
}
