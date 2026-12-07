import { useEffect, useRef, useState } from "react";
import { PaperPlaneTilt, X } from "@phosphor-icons/react";
import type { RoomChatMessage } from "../types/workspace";

interface RoomChatPanelProps {
  open: boolean;
  roomToken: string;
  messages: RoomChatMessage[];
  selfNodeId: string;
  onSend: (body: string) => void;
  onClose: () => void;
}

export function RoomChatPanel({
  open,
  roomToken,
  messages,
  selfNodeId,
  onSend,
  onClose,
}: RoomChatPanelProps) {
  const [draft, setDraft] = useState("");
  const endRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (open) {
      endRef.current?.scrollIntoView({ behavior: "smooth" });
    }
  }, [open, messages.length]);

  if (!open) return null;

  const submit = (e: React.FormEvent) => {
    e.preventDefault();
    const text = draft.trim();
    if (!text) return;
    onSend(text);
    setDraft("");
  };

  return (
    <aside
      data-allow-native-scroll="true"
      className="window-surface fixed right-5 top-16 z-40 flex h-[430px] w-80 flex-col overflow-hidden rounded-2xl border-white/12"
    >
      <div className="flex items-center justify-between border-b border-white/[0.08] px-3.5 py-2.5">
        <div className="flex items-center gap-2">
          <span className="h-2 w-2 rounded-full bg-teal-400 shadow-[0_0_8px_#2dd4bf]" />
          <span className="text-[12.5px] font-semibold text-slate-100">
            Room Chat
          </span>
          <span className="font-mono-code rounded-full bg-white/[0.06] px-2 py-0.5 text-[10px] text-slate-400">
            #{roomToken}
          </span>
        </div>
        <button
          type="button"
          onClick={onClose}
          aria-label="Close room chat"
          className="flex h-6 w-6 cursor-pointer items-center justify-center rounded-full text-slate-400 hover:bg-white/10 hover:text-slate-100"
        >
          <X size={12} />
        </button>
      </div>

      <div className="tcanvas-scroll flex-1 space-y-2.5 overflow-y-auto p-3 select-text">
        {messages.length === 0 ? (
          <div className="py-12 text-center text-[12px] leading-relaxed text-slate-500">
            LAN P2P room chat ready.
            <br />
            Messages sync directly across connected peers without any cloud server.
          </div>
        ) : (
          messages.map((m) => {
            const isSelf = m.senderId === selfNodeId;
            return (
              <div
                key={m.id}
                className={`flex flex-col ${isSelf ? "items-end" : "items-start"}`}
              >
                <div className="mb-0.5 flex items-center gap-1.5 px-1 text-[10.5px] text-slate-400">
                  <span
                    className="h-1.5 w-1.5 rounded-full"
                    style={{ backgroundColor: m.senderColor }}
                  />
                  <span className="font-medium text-slate-300">
                    {m.senderName}
                  </span>
                </div>
                <div
                  className={`max-w-[85%] rounded-2xl px-3.5 py-2 text-[13.5px] leading-relaxed ${
                    isSelf
                      ? "bg-teal-500/18 text-teal-50 ring-1 ring-teal-400/30"
                      : "bg-white/[0.06] text-slate-200 ring-1 ring-white/[0.07]"
                  }`}
                >
                  {m.body}
                </div>
              </div>
            );
          })
        )}
        <div ref={endRef} />
      </div>

      <form
        onSubmit={submit}
        className="flex items-center gap-1.5 border-t border-white/[0.07] bg-white/[0.02] p-2.5"
      >
        <input
          autoFocus
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          placeholder="Message teammates in this LAN room..."
          className="h-8 flex-1 rounded-xl border border-white/10 bg-black/35 px-3 text-[12px] text-slate-100 placeholder-slate-500 outline-none focus:border-teal-400/50"
        />
        <button
          type="submit"
          disabled={!draft.trim()}
          aria-label="Send chat message"
          className="flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-xl bg-teal-500/20 text-teal-200 hover:bg-teal-500/30 disabled:opacity-40"
        >
          <PaperPlaneTilt size={13} weight="fill" />
        </button>
      </form>
    </aside>
  );
}
