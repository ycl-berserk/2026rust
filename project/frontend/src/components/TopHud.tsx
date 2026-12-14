import { useEffect, useRef, useState } from "react";
import {
  ChatCircleDots,
  GearSix,
  Moon,
  PlugsConnected,
  ShieldWarning,
  Sun,
  Translate,
  UserPlus,
  UsersThree,
  X,
} from "@phosphor-icons/react";
import { useI18n } from "../lib/i18n";
import { MOD_PREFIX } from "../lib/platform";
import { useTheme } from "../lib/theme";
import type { PeerInfo, RoomInfo } from "../types/workspace";

import { InviteDialog } from "./InviteDialog";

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
  onKillAllLocalShells: () => void;
  onReconnectBackend: () => void;
  onEditName: () => void;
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
  onKillAllLocalShells,
  onReconnectBackend,
  onEditName,
}: TopHudProps) {
  const { locale, setLocale, toggleLocale, t } = useI18n();
  const { theme, setTheme, toggleTheme } = useTheme();
  const [inviteOpen, setInviteOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [peerAddrInput, setPeerAddrInput] = useState("");
  const settingsAreaRef = useRef<HTMLDivElement | null>(null);

  const followedPeer = peers.find((p) => p.id === followingPeerId) ?? null;
  const avatarRingBg = theme === "dark" ? "#090b10" : "#ffffff";

  // Close settings popover on outside click or Escape
  useEffect(() => {
    if (!settingsOpen) return;
    const onPointerDown = (e: PointerEvent) => {
      if (
        settingsAreaRef.current &&
        !settingsAreaRef.current.contains(e.target as Node)
      ) {
        setSettingsOpen(false);
      }
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") setSettingsOpen(false);
    };
    window.addEventListener("pointerdown", onPointerDown);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("pointerdown", onPointerDown);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [settingsOpen]);

  return (
    <>
      {inviteOpen && (
        <InviteDialog room={room} onClose={() => setInviteOpen(false)} />
      )}
      <header
        style={{ top: "max(1rem, env(safe-area-inset-top))" }}
        className="pointer-events-none fixed inset-x-0 z-40 flex items-center justify-between gap-2 px-3 sm:px-5"
      >
        {/* Top-Left Capsule */}
        <div className="pointer-events-auto hud-capsule flex max-w-[56vw] items-center gap-1.5 pl-2 pr-1.5 sm:max-w-none sm:gap-2 sm:pl-2.5 sm:pr-2">
          <div
            className="flex h-6 w-6 items-center justify-center rounded-full bg-teal-500/12 ring-1 ring-teal-500/35 dark:bg-teal-400/12 dark:ring-teal-400/35"
            aria-hidden="true"
          >
            <svg width="13" height="13" viewBox="0 0 16 16" fill="none">
              <path
                d="M8 1.6L13.5 4.8V11.2L8 14.4L2.5 11.2V4.8L8 1.6Z"
                stroke={theme === "dark" ? "#2dd4bf" : "#0d9488"}
                strokeWidth="1.4"
                strokeLinejoin="round"
              />
              <path
                d="M8 1.6V14.4M2.5 4.8L8 8L13.5 4.8"
                stroke={theme === "dark" ? "#2dd4bf" : "#0d9488"}
                strokeOpacity="0.65"
                strokeWidth="1.2"
                strokeLinejoin="round"
              />
            </svg>
          </div>

          <span className="hidden text-[13px] font-semibold tracking-tight text-slate-900 sm:inline dark:text-slate-100">
            TCanvas
          </span>

          <span
            title={t.roomTooltip(room.userName, room.tcpPort)}
            className="inner-pill font-mono-code hidden max-w-[21vw] truncate px-2 text-[11.5px] text-slate-600 sm:block sm:px-2.5 sm:leading-[22px] dark:text-slate-300"
          >
            #{room.token}
          </span>

          {room.isRustConnected ? (
            <div
              className="inner-pill font-mono-code flex items-center gap-1.5 border-emerald-500/30 bg-emerald-500/10 px-2 text-[11.5px] text-emerald-700 sm:px-2.5 dark:border-emerald-400/25 dark:text-emerald-300"
              title={t.connectedBackendTitle(room.tcpPort)}
            >
              <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-emerald-500 shadow-[0_0_8px_#34d399] animate-pulse-soft dark:bg-emerald-400" />
              <span>
                {t.onlineCount(peers.length + 1)}
                <span className="hidden md:inline"> · :{room.tcpPort}</span>
              </span>
            </div>
          ) : (
            <button
              type="button"
              onClick={onReconnectBackend}
              className="inner-pill font-mono-code flex cursor-pointer items-center gap-1.5 border-rose-500/35 bg-rose-500/12 px-2.5 text-[11.5px] text-rose-700 hover:bg-rose-500/20 dark:border-rose-400/35 dark:text-rose-300"
              title={t.backendOfflineTitle}
            >
              <span className="h-1.5 w-1.5 rounded-full bg-rose-500 dark:bg-rose-400" />
              <span>{t.backendOfflineRetry}</span>
            </button>
          )}

          <button
            type="button"
            onClick={() => setInviteOpen(true)}
            disabled={!room.isRustConnected}
            aria-label={t.inviteTeammates}
            title={t.inviteTeammates}
            className="flex h-7 cursor-pointer items-center justify-center gap-1 rounded-full bg-teal-600/12 px-2.5 text-[12px] font-medium text-teal-700 transition-colors hover:bg-teal-600/20 disabled:opacity-40 dark:bg-teal-400/12 dark:text-teal-200 dark:hover:bg-teal-400/22"
          >
            <UserPlus size={14} />
            <span>{t.invite}</span>
          </button>
        </div>

        {/* Top-Right Capsule */}
        <div
          ref={settingsAreaRef}
          className="pointer-events-auto relative flex items-center"
        >
          <div className="hud-capsule flex items-center gap-1.5 pl-2 pr-1.5 sm:gap-2">
            {/* Real Self + Connected LAN Peer Avatars */}
            <div className="flex items-center gap-1">
              <button
                type="button"
                onClick={onEditName}
                disabled={!room.isRustConnected}
                aria-label={t.editName}
                title={t.editNameTooltip(room.userName)}
                style={{
                  background: "linear-gradient(135deg, #0d9488, #2dd4bf)",
                  boxShadow: `0 0 0 2px ${avatarRingBg}, 0 0 0 3px #2dd4bf88`,
                }}
                className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full text-[10px] font-bold text-slate-950 hover:brightness-110"
              >
                {(Array.from(room.userName)[0] ?? "?").toUpperCase()}
              </button>

              {peers.slice(0, 4).map((peer, index) => {
                const isFollowed = peer.id === followingPeerId;
                return (
                  <button
                    key={peer.id}
                    type="button"
                    onClick={() => onToggleFollow(isFollowed ? null : peer.id)}
                    title={
                      isFollowed
                        ? t.stopFollowing(peer.name)
                        : `${t.followPeer(peer.name)} (${peer.activity})`
                    }
                    style={{
                      background: peer.avatarBg,
                      boxShadow: isFollowed
                        ? `0 0 0 2px ${avatarRingBg}, 0 0 0 3.5px ${peer.color}`
                        : `0 0 0 2px ${avatarRingBg}, 0 0 0 3px ${peer.color}88`,
                    }}
                    className={`relative ${index > 0 ? "hidden md:flex" : "flex"} h-6 w-6 cursor-pointer items-center justify-center rounded-full text-[10px] font-bold text-slate-950 transition-transform hover:z-10 hover:scale-105`}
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
                  boxShadow: `0 0 14px -3px ${followedPeer.color}55`,
                  color: followedPeer.color,
                }}
                className="inner-pill hidden max-w-[14vw] cursor-pointer items-center gap-1.5 bg-teal-500/10 px-2.5 text-[12px] font-medium md:flex"
                title={t.detachFollowHint}
              >
                <span
                  className="h-1.5 w-1.5 rounded-full"
                  style={{ backgroundColor: followedPeer.color }}
                />
                <span className="truncate">{t.followingPeer(followedPeer.name)}</span>
                <X size={11} weight="bold" className="opacity-70" />
              </button>
            ) : peers.length > 0 ? (
              <button
                type="button"
                onClick={() => onToggleFollow(peers[0].id)}
                className="inner-pill hidden max-w-[14vw] cursor-pointer items-center gap-1.5 px-2.5 text-[12px] font-medium text-slate-600 hover:text-slate-900 md:flex dark:text-slate-300 dark:hover:text-slate-100"
                title={t.followHint}
              >
                <UsersThree size={13} />
                <span className="truncate">{t.followPeer(peers[0].name)}</span>
              </button>
            ) : room.userName ? (
              <button
                type="button"
                onClick={onEditName}
                disabled={!room.isRustConnected}
                className="inner-pill hidden max-w-[14vw] cursor-pointer truncate px-2.5 text-[12px] font-medium text-slate-700 sm:block dark:text-slate-300"
              >
                {room.userName}
              </button>
            ) : null}

            {/* Room Chat Toggle Button */}
            <button
              type="button"
              onClick={onToggleChat}
              aria-label={t.toggleRoomChat}
              aria-pressed={chatOpen}
              title={t.roomChat}
              className={`relative flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors ${
                chatOpen
                  ? "bg-teal-500/18 text-teal-700 ring-1 ring-teal-500/40 dark:bg-teal-500/20 dark:text-teal-200 dark:ring-teal-400/40"
                  : "text-slate-500 hover:bg-slate-900/6 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-white/8 dark:hover:text-slate-100"
              }`}
            >
              <ChatCircleDots size={15} weight={chatOpen ? "fill" : "regular"} />
              {unreadChatCount > 0 && !chatOpen && (
                <span className="absolute right-0.5 top-0.5 flex h-3.5 min-w-3.5 items-center justify-center rounded-full bg-teal-500 px-0.5 text-[9px] font-bold text-white dark:bg-teal-400 dark:text-slate-950">
                  {unreadChatCount}
                </span>
              )}
            </button>

            {/* Quick Language Switch Button (中文 / EN) */}
            <button
              type="button"
              onClick={toggleLocale}
              aria-label={t.switchLanguage}
              title={t.switchLanguage}
              className="inner-pill flex h-7 cursor-pointer items-center gap-1 px-2 text-[11px] font-medium text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-slate-100"
            >
              <Translate size={13} />
              <span>{t.langToggleLabel}</span>
            </button>

            {/* Quick Light / Dark Theme Toggle */}
            <button
              type="button"
              onClick={toggleTheme}
              aria-label={theme === "dark" ? t.switchToLight : t.switchToDark}
              title={theme === "dark" ? t.switchToLight : t.switchToDark}
              className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-full text-slate-500 transition-colors hover:bg-slate-900/6 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-white/8 dark:hover:text-slate-100"
            >
              {theme === "dark" ? <Sun size={15} /> : <Moon size={15} />}
            </button>

            {/* Settings Button */}
            <button
              type="button"
              onClick={() => setSettingsOpen((prev) => !prev)}
              aria-label={t.settings}
              aria-expanded={settingsOpen}
              title={t.settings}
              className={`flex h-7 w-7 cursor-pointer items-center justify-center rounded-full transition-colors ${
                settingsOpen
                  ? "bg-slate-900/10 text-slate-900 dark:bg-white/12 dark:text-slate-100"
                  : "text-slate-500 hover:bg-slate-900/6 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-white/8 dark:hover:text-slate-100"
              }`}
            >
              <GearSix size={15} weight="regular" />
            </button>
          </div>

          {/* Minimal sshx-style Settings Popover */}
          {settingsOpen && (
            <div
              data-allow-native-scroll="true"
              className="window-surface absolute right-0 top-12 w-68 max-w-[92vw] rounded-2xl p-3 text-[12px] text-slate-700 dark:text-slate-200"
            >
              <div className="mb-2.5 flex items-center justify-between px-1">
                <span className="text-[12.5px] font-semibold text-slate-900 dark:text-slate-100">
                  {t.settings}
                </span>
                <button
                  type="button"
                  onClick={() => setSettingsOpen(false)}
                  aria-label={t.closeInvite}
                  className="flex h-5 w-5 cursor-pointer items-center justify-center rounded-full text-slate-400 hover:bg-slate-900/8 hover:text-slate-800 dark:hover:bg-white/10 dark:hover:text-slate-100"
                >
                  <X size={11} />
                </button>
              </div>

              <div className="space-y-1.5">
                {/* Theme Switcher */}
                <div className="flex items-center justify-between rounded-xl px-1.5 py-1.5">
                  <span className="font-medium text-slate-700 dark:text-slate-200">
                    {t.theme}
                  </span>
                  <div className="flex rounded-lg bg-slate-900/6 p-0.5 dark:bg-white/6">
                    <button
                      type="button"
                      onClick={() => setTheme("dark")}
                      className={`flex cursor-pointer items-center gap-1 rounded-md px-2 py-1 text-[11px] font-medium transition-colors ${
                        theme === "dark"
                          ? "bg-white/14 text-slate-50 shadow-xs"
                          : "text-slate-500 hover:text-slate-800 dark:text-slate-400 dark:hover:text-slate-200"
                      }`}
                    >
                      <Moon size={11} />
                      <span>{t.themeDark}</span>
                    </button>
                    <button
                      type="button"
                      onClick={() => setTheme("light")}
                      className={`flex cursor-pointer items-center gap-1 rounded-md px-2 py-1 text-[11px] font-medium transition-colors ${
                        theme === "light"
                          ? "bg-white text-slate-900 shadow-xs"
                          : "text-slate-500 hover:text-slate-800 dark:text-slate-400 dark:hover:text-slate-200"
                      }`}
                    >
                      <Sun size={11} />
                      <span>{t.themeLight}</span>
                    </button>
                  </div>
                </div>

                {/* Language Switcher */}
                <div className="flex items-center justify-between rounded-xl px-1.5 py-1.5">
                  <span className="font-medium text-slate-700 dark:text-slate-200">
                    {t.language}
                  </span>
                  <div className="flex rounded-lg bg-slate-900/6 p-0.5 dark:bg-white/6">
                    <button
                      type="button"
                      onClick={() => setLocale("zh")}
                      className={`cursor-pointer rounded-md px-2.5 py-1 text-[11px] font-medium transition-colors ${
                        locale === "zh"
                          ? "bg-white text-slate-900 shadow-xs dark:bg-white/14 dark:text-slate-50"
                          : "text-slate-500 hover:text-slate-800 dark:text-slate-400 dark:hover:text-slate-200"
                      }`}
                    >
                      {t.langZh}
                    </button>
                    <button
                      type="button"
                      onClick={() => setLocale("en")}
                      className={`cursor-pointer rounded-md px-2.5 py-1 text-[11px] font-medium transition-colors ${
                        locale === "en"
                          ? "bg-white text-slate-900 shadow-xs dark:bg-white/14 dark:text-slate-50"
                          : "text-slate-500 hover:text-slate-800 dark:text-slate-400 dark:hover:text-slate-200"
                      }`}
                    >
                      {t.langEn}
                    </button>
                  </div>
                </div>

                {/* Font Size */}
                <div className="flex items-center justify-between rounded-xl px-1.5 py-1.5">
                  <span className="font-medium text-slate-700 dark:text-slate-200">
                    {t.fontSize}
                  </span>
                  <div className="flex items-center gap-1">
                    <button
                      type="button"
                      onClick={() =>
                        onChangeFontSize(Math.max(12, contentFontSize - 1))
                      }
                      title={t.decreaseFont}
                      className="inner-pill font-mono-code flex w-7 cursor-pointer items-center justify-center text-[11px] text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-slate-100"
                    >
                      A-
                    </button>
                    <button
                      type="button"
                      onClick={() => onChangeFontSize(15)}
                      title={t.resetFont}
                      className="font-mono-code min-w-[38px] cursor-pointer text-center text-[11.5px] font-medium text-teal-700 hover:text-teal-600 dark:text-teal-300 dark:hover:text-teal-200"
                    >
                      {contentFontSize}px
                    </button>
                    <button
                      type="button"
                      onClick={() =>
                        onChangeFontSize(Math.min(24, contentFontSize + 1))
                      }
                      title={t.increaseFont}
                      className="inner-pill font-mono-code flex w-7 cursor-pointer items-center justify-center text-[11px] text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-slate-100"
                    >
                      A+
                    </button>
                  </div>
                </div>

                {/* Auto-save */}
                <button
                  type="button"
                  role="switch"
                  aria-checked={room.autoSaveLocal}
                  onClick={onToggleAutoSave}
                  className="flex w-full cursor-pointer items-center justify-between rounded-xl px-1.5 py-1.5 text-left transition-colors hover:bg-slate-900/4 dark:hover:bg-white/5"
                >
                  <span className="font-medium text-slate-700 dark:text-slate-200">
                    {t.autoSave}
                  </span>
                  <span
                    className={`relative inline-flex h-5 w-9 shrink-0 items-center rounded-full transition-colors ${
                      room.autoSaveLocal
                        ? "bg-teal-600 dark:bg-teal-400"
                        : "bg-slate-300 dark:bg-white/15"
                    }`}
                  >
                    <span
                      className={`inline-block h-3.5 w-3.5 rounded-full bg-white shadow-xs transition-transform dark:bg-slate-950 ${
                        room.autoSaveLocal ? "translate-x-[18px]" : "translate-x-[3px]"
                      }`}
                    />
                  </span>
                </button>

                <div className="my-1.5 h-px bg-slate-900/8 dark:bg-white/8" />

                {/* Direct P2P Connect */}
                <form
                  onSubmit={(e) => {
                    e.preventDefault();
                    if (!peerAddrInput.trim()) return;
                    onConnectPeerAddr(peerAddrInput.trim());
                    setPeerAddrInput("");
                    setSettingsOpen(false);
                  }}
                  className="px-1 py-0.5"
                >
                  <div className="mb-1.5 flex items-center justify-between text-[11px] text-slate-500 dark:text-slate-400">
                    <span className="flex items-center gap-1">
                      <PlugsConnected
                        size={12}
                        className="text-teal-600 dark:text-teal-300"
                      />
                      <span>{t.connectPeer}</span>
                    </span>
                    {room.tcpPort > 0 && (
                      <span className="font-mono-code text-[10px] text-slate-400 dark:text-slate-500">
                        {room.lanIp}:{room.tcpPort}
                      </span>
                    )}
                  </div>
                  <div className="flex items-center gap-1.5">
                    <input
                      value={peerAddrInput}
                      onChange={(e) => setPeerAddrInput(e.target.value)}
                      placeholder="192.168.1.23:41234"
                      className="font-mono-code h-7 flex-1 rounded-lg border border-slate-900/12 bg-slate-100/80 px-2 text-[11.5px] text-slate-800 placeholder-slate-400 outline-none focus:border-teal-500 dark:border-white/10 dark:bg-black/30 dark:text-slate-100 dark:placeholder-slate-600 dark:focus:border-teal-400/50"
                    />
                    <button
                      type="submit"
                      className="inner-pill cursor-pointer px-2.5 text-[11px] font-medium text-teal-700 dark:text-teal-200"
                    >
                      {t.connectPeerBtn}
                    </button>
                  </div>
                </form>

                <div className="my-1.5 h-px bg-slate-900/8 dark:bg-white/8" />

                {/* Emergency Stop Local Shells */}
                <button
                  type="button"
                  onClick={() => {
                    setSettingsOpen(false);
                    onKillAllLocalShells();
                  }}
                  className="flex w-full cursor-pointer items-center justify-between rounded-xl px-2 py-2 text-left text-rose-600 transition-colors hover:bg-rose-500/10 dark:text-rose-300"
                >
                  <span className="flex items-center gap-2 font-medium">
                    <ShieldWarning size={14} />
                    <span>{t.killLocalShells}</span>
                  </span>
                  <kbd className="font-mono-code text-[10px] opacity-65">
                    {MOD_PREFIX}⇧K
                  </kbd>
                </button>
              </div>
            </div>
          )}
        </div>
      </header>
    </>
  );
}
