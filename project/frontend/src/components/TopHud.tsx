import { useState } from "react";
import {
  ChatCircleDots,
  Check,
  Copy,
  Devices,
  GearSix,
  PlugsConnected,
  ShieldWarning,
  TerminalWindow,
  UsersThree,
  X,
} from "@phosphor-icons/react";
import { copyTextSafe, detectClientOsLabel, MOD_PREFIX } from "../lib/platform";
import type { PeerInfo, RoomInfo } from "../types/workspace";

interface TopHudProps {
  room: RoomInfo;
  peers: PeerInfo[];
  followingPeerId: string | null;
  chatOpen: boolean;
  unreadChatCount: number;
  contentFontSize: number;
  onChangeFontSize: (next: number) => void;
  onToggleChat: () => void;
  onToggleFollow: (peerId: string | null) => void;
  onToggleAutoSave: () => void;
  onConnectPeerAddr: (addr: string) => void;
  onRequestHostShell: () => void;
  onKillAllLocalShells: () => void;
  onReconnectBackend: () => void;
  onNotify: (msg: string) => void;
}

export function TopHud({
  room,
  peers,
  followingPeerId,
  chatOpen,
  unreadChatCount,
  contentFontSize,
  onChangeFontSize,
  onToggleChat,
  onToggleFollow,
  onToggleAutoSave,
  onConnectPeerAddr,
  onRequestHostShell,
  onKillAllLocalShells,
  onReconnectBackend,
  onNotify,
}: TopHudProps) {
  const [copied, setCopied] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [peerAddrInput, setPeerAddrInput] = useState("");

  const followedPeer = peers.find((p) => p.id === followingPeerId) ?? null;

  const handleCopyInvite = async () => {
    const hostAddr = `${room.lanIp || "127.0.0.1"}:${room.tcpPort}`;
    const cmd = room.tcpPort
      ? `cargo run -p tcanvas-desktop -- --room ${room.token} --name Bob --bridge-port 9529 --connect ${hostAddr}`
      : `tcanvas --room ${room.token}`;
    await copyTextSafe(cmd);
    setCopied(true);
    onNotify(
      room.tcpPort
        ? `Copied LAN join command (${hostAddr})`
        : `Copied room token #${room.token}`
    );
    window.setTimeout(() => setCopied(false), 1600);
  };

  const lanWebUrl = `http://${room.lanIp || "127.0.0.1"}:${new URLSearchParams(window.location.search).get("bridge") || (window.location.port && window.location.port !== "1420" ? window.location.port : "9528")}`;

  return (
    <header
      style={{ top: "max(1rem, env(safe-area-inset-top))" }}
      className="pointer-events-none fixed inset-x-0 z-40 flex items-center justify-between gap-2 px-3 sm:px-5"
    >
      {/* Top-Left Capsule */}
      <div className="pointer-events-auto hud-capsule flex max-w-[56vw] items-center gap-1.5 pl-2 pr-1.5 sm:max-w-none sm:gap-2 sm:pl-2.5 sm:pr-2">
        <div
          className="flex h-6 w-6 items-center justify-center rounded-full bg-teal-400/12 ring-1 ring-teal-400/35"
          aria-hidden="true"
        >
          <svg width="13" height="13" viewBox="0 0 16 16" fill="none">
            <path
              d="M8 1.6L13.5 4.8V11.2L8 14.4L2.5 11.2V4.8L8 1.6Z"
              stroke="#2dd4bf"
              strokeWidth="1.4"
              strokeLinejoin="round"
            />
            <path
              d="M8 1.6V14.4M2.5 4.8L8 8L13.5 4.8"
              stroke="#2dd4bf"
              strokeOpacity="0.65"
              strokeWidth="1.2"
              strokeLinejoin="round"
            />
          </svg>
        </div>

        <span className="hidden text-[13px] font-semibold tracking-tight text-slate-100 sm:inline">
          TCanvas
        </span>

        <span
          title={`User: ${room.userName} · P2P TCP port: ${room.tcpPort || "offline"}`}
          className="inner-pill font-mono-code flex max-w-[96px] items-center truncate px-2 text-[11.5px] text-slate-300 sm:max-w-none sm:px-2.5"
        >
          #{room.token}
        </span>

        {room.isRustConnected ? (
          <div
            className="inner-pill font-mono-code flex items-center gap-1.5 border-emerald-400/25 bg-emerald-500/10 px-2 text-[11.5px] text-emerald-300 sm:px-2.5"
            title={`Connected to local Rust P2P backend (TCP :${room.tcpPort})`}
          >
            <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-400 shadow-[0_0_8px_#34d399] animate-pulse-soft" />
            <span>
              {room.peerCount} LAN
              <span className="hidden md:inline"> · :{room.tcpPort}</span>
            </span>
          </div>
        ) : (
          <button
            type="button"
            onClick={onReconnectBackend}
            className="inner-pill font-mono-code flex cursor-pointer items-center gap-1.5 border-rose-400/35 bg-rose-500/12 px-2.5 text-[11.5px] text-rose-300 hover:bg-rose-500/20"
            title="Click to reconnect to local Rust backend"
          >
            <span className="h-1.5 w-1.5 rounded-full bg-rose-400" />
            <span>Backend Offline · Retry</span>
          </button>
        )}

        <button
          type="button"
          onClick={handleCopyInvite}
          aria-label="Copy LAN peer join command"
          title="Copy command to join this room from another device or window"
          className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full text-slate-400 transition-colors hover:bg-white/8 hover:text-slate-100"
        >
          {copied ? (
            <Check size={13} weight="bold" className="text-emerald-400" />
          ) : (
            <Copy size={13} weight="regular" />
          )}
        </button>
      </div>

      {/* Top-Right Capsule */}
      <div className="pointer-events-auto relative flex items-center">
        <div className="hud-capsule flex items-center gap-2 pl-2 pr-1.5">
          {/* Real Self + Connected LAN Peer Avatars */}
          <div className="flex items-center gap-1">
            <span
              title={`${room.userName} (You)`}
              style={{
                background: "linear-gradient(135deg, #0d9488, #2dd4bf)",
                boxShadow: "0 0 0 2px #090b10, 0 0 0 3px #2dd4bf88",
              }}
              className="flex h-6 w-6 items-center justify-center rounded-full text-[10px] font-bold text-slate-950"
            >
              {(room.userName[0] ?? "Y").toUpperCase()}
            </span>

            {peers.map((peer) => {
              const isFollowed = peer.id === followingPeerId;
              return (
                <button
                  key={peer.id}
                  type="button"
                  onClick={() => onToggleFollow(isFollowed ? null : peer.id)}
                  title={
                    isFollowed
                      ? `Stop following ${peer.name}`
                      : `Follow ${peer.name} (${peer.activity})`
                  }
                  style={{
                    background: peer.avatarBg,
                    boxShadow: isFollowed
                      ? `0 0 0 2px #090b10, 0 0 0 3.5px ${peer.color}`
                      : `0 0 0 2px #090b10, 0 0 0 3px ${peer.color}88`,
                  }}
                  className="relative flex h-6 w-6 cursor-pointer items-center justify-center rounded-full text-[10px] font-bold text-slate-950 transition-transform hover:z-10 hover:scale-105"
                >
                  {peer.initials}
                </button>
              );
            })}
          </div>

          {/* Active Follow / Local Identity Pill */}
          {followedPeer ? (
            <button
              type="button"
              onClick={() => onToggleFollow(null)}
              style={{
                borderColor: `${followedPeer.color}88`,
                boxShadow: `0 0 14px -3px ${followedPeer.color}66`,
                color: followedPeer.color,
              }}
              className="inner-pill flex cursor-pointer items-center gap-1.5 bg-teal-500/10 px-2.5 text-[12px] font-medium"
              title="Click or scroll canvas to detach follow mode"
            >
              <span
                className="h-1.5 w-1.5 rounded-full"
                style={{ backgroundColor: followedPeer.color }}
              />
              <span>Following {followedPeer.name}</span>
              <X size={11} weight="bold" className="opacity-70" />
            </button>
          ) : peers.length > 0 ? (
            <button
              type="button"
              onClick={() => onToggleFollow(peers[0].id)}
              className="inner-pill flex cursor-pointer items-center gap-1.5 px-2.5 text-[12px] font-medium text-slate-300 hover:text-slate-100"
              title="Follow a connected LAN peer's viewport & scroll"
            >
              <UsersThree size={13} />
              <span>Follow {peers[0].name}</span>
            </button>
          ) : (
            <span className="inner-pill flex items-center gap-1.5 px-2.5 text-[12px] font-medium text-slate-300">
              <span>{room.userName}</span>
            </span>
          )}

          {/* Room Chat Toggle Button */}
          <button
            type="button"
            onClick={onToggleChat}
            aria-label="Toggle LAN room chat"
            aria-pressed={chatOpen}
            title="LAN Room Chat"
            className={`relative flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors ${
              chatOpen
                ? "bg-teal-500/20 text-teal-200 ring-1 ring-teal-400/40"
                : "text-slate-400 hover:bg-white/8 hover:text-slate-100"
            }`}
          >
            <ChatCircleDots size={15} weight={chatOpen ? "fill" : "regular"} />
            {unreadChatCount > 0 && !chatOpen && (
              <span className="absolute right-0.5 top-0.5 flex h-3.5 min-w-3.5 items-center justify-center rounded-full bg-teal-400 px-0.5 text-[9px] font-bold text-slate-950">
                {unreadChatCount}
              </span>
            )}
          </button>

          {/* Settings Button */}
          <button
            type="button"
            onClick={() => setSettingsOpen((prev) => !prev)}
            aria-label="Workspace settings"
            aria-expanded={settingsOpen}
            className={`flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors ${
              settingsOpen
                ? "bg-white/12 text-slate-100"
                : "text-slate-400 hover:bg-white/8 hover:text-slate-100"
            }`}
          >
            <GearSix size={15} weight="regular" />
          </button>
        </div>

        {/* Settings & LAN P2P Popover */}
        {settingsOpen && (
          <div className="window-surface absolute right-0 top-12 w-80 rounded-2xl p-3 text-[12px] text-slate-200">
            <div className="mb-2 flex items-center justify-between px-1">
              <span className="font-semibold text-slate-100">
                P2P Workspace Control
              </span>
              <span className="font-mono-code rounded-full bg-white/6 px-2 py-0.5 text-[10px] text-emerald-300">
                {room.isTauriRuntime
                  ? "Tauri Native"
                  : room.isRustConnected
                    ? "Rust P2P Live"
                    : "Offline"}
              </span>
            </div>

            {/* Zero-Install Cross-Device Browser URL (Windows / macOS / Linux / Huawei HarmonyOS) */}
            {room.isRustConnected && (
              <div className="mb-2 rounded-xl border border-white/[0.07] bg-white/[0.02] p-2">
                <div className="mb-1 flex items-center justify-between text-[11px] text-slate-400">
                  <span className="flex items-center gap-1">
                    <Devices size={12} className="text-sky-300" />
                    Cross-Device Browser Join
                  </span>
                  <span className="font-mono-code text-[10px] text-slate-500">
                    {detectClientOsLabel()}
                  </span>
                </div>
                <div className="flex items-center gap-1.5">
                  <code className="font-mono-code flex-1 truncate rounded-lg bg-black/30 px-2 py-1 text-[11px] text-sky-200">
                    {lanWebUrl}
                  </code>
                  <button
                    type="button"
                    onClick={async () => {
                      await copyTextSafe(lanWebUrl);
                      onNotify(`Copied LAN web URL: ${lanWebUrl}`);
                    }}
                    className="inner-pill cursor-pointer px-2 text-[10.5px] text-slate-200"
                  >
                    Copy
                  </button>
                </div>
              </div>
            )}

            {/* Direct TCP Connect (Cross-subnet or Localhost Multi-Node) */}
            <form
              onSubmit={(e) => {
                e.preventDefault();
                if (!peerAddrInput.trim()) return;
                onConnectPeerAddr(peerAddrInput.trim());
                setPeerAddrInput("");
                setSettingsOpen(false);
              }}
              className="mb-2 rounded-xl border border-white/[0.07] bg-white/[0.02] p-2"
            >
              <div className="mb-1.5 flex items-center justify-between text-[11px] text-slate-400">
                <span className="flex items-center gap-1">
                  <PlugsConnected size={12} className="text-teal-300" />
                  Connect LAN Peer (IP:PORT)
                </span>
                {room.tcpPort > 0 && (
                  <span className="font-mono-code text-[10px] text-teal-300/80">
                    {room.lanIp}:{room.tcpPort}
                  </span>
                )}
              </div>
              <div className="flex items-center gap-1.5">
                <input
                  value={peerAddrInput}
                  onChange={(e) => setPeerAddrInput(e.target.value)}
                  placeholder="127.0.0.1:41234"
                  className="font-mono-code h-7 flex-1 rounded-lg border border-white/10 bg-black/30 px-2 text-[11.5px] text-slate-100 placeholder-slate-600 outline-none focus:border-teal-400/50"
                />
                <button
                  type="submit"
                  className="inner-pill cursor-pointer px-2.5 text-[11px] font-medium text-teal-200"
                >
                  Dial
                </button>
              </div>
            </form>

            <div className="space-y-1">
              {/* Adjustable Content Font Size (Terminal / Markdown / Code) */}
              <div className="flex items-center justify-between rounded-xl px-2 py-2 hover:bg-white/5">
                <div>
                  <div className="font-medium text-slate-200">
                    Content font size
                  </div>
                  <div className="text-[11px] text-slate-400">
                    Shell, Markdown &amp; Code readability
                  </div>
                </div>
                <div className="flex items-center gap-1">
                  <button
                    type="button"
                    onClick={() => onChangeFontSize(Math.max(12, contentFontSize - 1))}
                    title="Decrease font size"
                    className="inner-pill font-mono-code flex w-7 cursor-pointer items-center justify-center text-[11px] text-slate-300 hover:text-slate-100"
                  >
                    A-
                  </button>
                  <button
                    type="button"
                    onClick={() => onChangeFontSize(15)}
                    title="Reset to default 15px"
                    className="font-mono-code min-w-[38px] cursor-pointer text-center text-[11.5px] font-medium text-teal-300 hover:text-teal-200"
                  >
                    {contentFontSize}px
                  </button>
                  <button
                    type="button"
                    onClick={() => onChangeFontSize(Math.min(24, contentFontSize + 1))}
                    title="Increase font size"
                    className="inner-pill font-mono-code flex w-7 cursor-pointer items-center justify-center text-[11px] text-slate-300 hover:text-slate-100"
                  >
                    A+
                  </button>
                </div>
              </div>

              <label className="flex cursor-pointer items-center justify-between rounded-xl px-2 py-2 hover:bg-white/5">
                <div>
                  <div className="font-medium text-slate-200">
                    Auto-save to local disk
                  </div>
                  <div className="text-[11px] text-slate-400">
                    Atomically write bound Markdown/Code on edit
                  </div>
                </div>
                <input
                  type="checkbox"
                  checked={room.autoSaveLocal}
                  onChange={onToggleAutoSave}
                  className="h-4 w-4 accent-teal-400"
                />
              </label>

              <div className="my-1 h-px bg-white/8" />

              <button
                type="button"
                onClick={() => {
                  setSettingsOpen(false);
                  onRequestHostShell();
                }}
                className="flex w-full cursor-pointer items-center gap-2 rounded-xl px-2 py-2 text-left text-sky-300 transition-colors hover:bg-sky-500/10"
              >
                <TerminalWindow size={15} />
                <div>
                  <div className="font-medium">Request @host Shared Shell</div>
                  <div className="text-[11px] text-sky-300/70">
                    TUI equivalent: :new shell @host
                  </div>
                </div>
              </button>

              <button
                type="button"
                onClick={() => {
                  setSettingsOpen(false);
                  onKillAllLocalShells();
                }}
                className="flex w-full cursor-pointer items-center gap-2 rounded-xl px-2 py-2 text-left text-rose-300 transition-colors hover:bg-rose-500/10"
              >
                <ShieldWarning size={15} />
                <div>
                  <div className="font-medium">Kill All Local Shared Shells</div>
                  <div className="text-[11px] text-rose-300/70">
                    Emergency fuse · Shortcut: {MOD_PREFIX}Shift+K
                  </div>
                </div>
              </button>
            </div>
          </div>
        )}
      </div>
    </header>
  );
}
