import { useEffect, useRef, useState } from "react";
import { ArrowRight, Cube, User, X } from "@phosphor-icons/react";
import { useI18n } from "../lib/i18n";
import { saveName, validName } from "../lib/profile";
import type { RoomInfo } from "../types/workspace";

interface NameDialogProps {
  room: RoomInfo;
  onSave: (name: string) => void;
  onCancel: () => void;
}

export function NameDialog({ room, onSave, onCancel }: NameDialogProps) {
  const { t } = useI18n();
  const dialog = useRef<HTMLDialogElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const [draft, setDraft] = useState(room.userName);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const editing = Boolean(room.userName);
  const name = draft.trim();
  const count = Array.from(name).length;
  const invalid = !validName(draft);

  useEffect(() => {
    const element = dialog.current!;
    element.showModal();
    input.current?.select();
    return () => element.close();
  }, []);

  async function submit(event: React.FormEvent) {
    event.preventDefault();
    if (busy || invalid) return;
    setBusy(true);
    if (await saveName(room.isGuest, name)) {
      onSave(name);
    } else {
      setError(t.nicknameSaveFailed);
      setBusy(false);
    }
  }

  return (
    <dialog
      ref={dialog}
      aria-labelledby="name-title"
      onCancel={(event) => {
        event.preventDefault();
        if (editing && !busy) onCancel();
      }}
      className="window-surface m-auto w-[min(23rem,92vw)] rounded-2xl text-slate-900 backdrop:bg-black/45 backdrop:backdrop-blur-xs dark:text-slate-100 dark:backdrop:bg-[#05070c]/80"
    >
      <form onSubmit={submit} className="p-5 sm:p-6">
        <div className="mb-5 flex items-center gap-2 text-sm font-semibold">
          <Cube className="text-teal-600 dark:text-teal-300" size={20} weight="duotone" />
          <span>TCanvas</span>
          <span className="font-mono-code ml-1 truncate rounded-md bg-slate-900/6 px-2 py-0.5 text-xs font-normal text-slate-600 dark:bg-white/5 dark:text-slate-300">
            #{room.token}
          </span>
          {editing && (
            <button
              type="button"
              aria-label={t.cancelEdit}
              disabled={busy}
              onClick={onCancel}
              className="ml-auto cursor-pointer rounded-full p-1.5 text-slate-400 hover:bg-slate-900/8 hover:text-slate-900 dark:hover:bg-white/10 dark:hover:text-white"
            >
              <X size={15} />
            </button>
          )}
        </div>
        <h1 id="name-title" className="text-lg font-semibold">
          {editing ? t.renameTitle : t.chooseNameTitle}
        </h1>
        <p className="mt-1 text-[12.5px] text-slate-500 dark:text-slate-400">
          {room.isGuest ? t.guestNameHint : t.hostNameHint}
        </p>
        <label
          htmlFor="profile-name"
          className="mt-5 mb-1.5 flex items-center justify-between text-[12px] text-slate-600 dark:text-slate-300"
        >
          <span>{t.nicknameLabel}</span>
          <span className={count > 24 ? "text-rose-500 dark:text-rose-300" : "text-slate-400"}>
            {count} / 24
          </span>
        </label>
        <div className="flex h-11 items-center gap-3 rounded-xl border border-slate-900/15 bg-slate-100/80 px-3 focus-within:border-teal-500 focus-within:ring-2 focus-within:ring-teal-500/15 dark:border-white/15 dark:bg-black/25 dark:focus-within:border-teal-400/70">
          <span
            aria-hidden="true"
            className="grid size-7 shrink-0 place-items-center rounded-full bg-teal-500/15 text-sm font-semibold text-teal-700 dark:bg-teal-400/15 dark:text-teal-200"
          >
            {name ? Array.from(name)[0].toUpperCase() : <User size={15} />}
          </span>
          <input
            ref={input}
            id="profile-name"
            autoComplete="nickname"
            placeholder={t.nicknamePlaceholder}
            value={draft}
            disabled={busy}
            aria-invalid={invalid && !!draft}
            aria-describedby="profile-help"
            onChange={(event) => {
              setDraft(event.target.value);
              setError("");
            }}
            className="min-w-0 flex-1 bg-transparent text-[15px] text-slate-900 outline-none placeholder:text-slate-400 dark:text-slate-100 dark:placeholder:text-slate-500"
          />
        </div>
        <p
          id="profile-help"
          aria-live="polite"
          className="mt-2 text-[11.5px] leading-5 text-slate-500 dark:text-slate-400"
        >
          {error || (invalid && draft ? t.nicknameInvalid : t.nicknameSavedHint)}
        </p>
        <button
          type="submit"
          disabled={busy || invalid}
          className="mt-4 flex h-10 w-full cursor-pointer items-center justify-center gap-2 rounded-xl bg-teal-600 text-sm font-semibold text-white transition-colors hover:bg-teal-500 disabled:cursor-not-allowed disabled:opacity-45 dark:bg-teal-300 dark:text-slate-950 dark:hover:bg-teal-200"
        >
          <span>{busy ? t.saving : editing ? t.saveName : t.enterRoom}</span>
          <ArrowRight weight="bold" size={15} />
        </button>
      </form>
    </dialog>
  );
}
