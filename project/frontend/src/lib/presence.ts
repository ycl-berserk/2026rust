import type { PeerInfo, WidgetScrollPresence } from "../types/workspace";
import type { RustBackendStatus, RustPeerPresence } from "./bridge";
import { deterministicPeerColor, peerAvatarGradient } from "./widgetCodec.ts";

type SendPresence = (seq: number, heartbeat: boolean) => void;

/** Send the leading sample and retain the latest sample during each 45 ms interval. */
export class PresenceThrottle {
  private last = -Infinity;
  private seq = 0;
  private timer?: number;
  private pending?: SendPresence;
  private latest?: SendPresence;

  get elapsed() { return performance.now() - this.last; }

  post(send: SendPresence, force = false) {
    this.pending = send;
    const delay = 45 - this.elapsed;
    if (force || delay <= 0) this.flush();
    else this.timer ??= window.setTimeout(() => this.flush(), delay);
  }

  private flush() {
    const send = this.pending;
    this.cancel();
    if (!send) return;
    this.latest = send;
    this.last = performance.now();
    send(++this.seq, false);
  }

  // Driven by SSE so a background tab need not run a one-second JS timer.
  // Mouse/scroll updates already prove liveness. Never replace a queued move.
  heartbeat() {
    if (!this.latest || this.pending || this.elapsed < 750) return;
    this.last = performance.now();
    this.latest(++this.seq, true);
  }

  cancel() {
    if (this.timer !== undefined) window.clearTimeout(this.timer);
    this.timer = undefined;
    this.pending = undefined;
    this.latest = undefined;
    this.last = -Infinity;
  }
}

export function shouldSyncScroll(
  previous: WidgetScrollPresence | undefined,
  next: WidgetScrollPresence,
  lastLocal: number | undefined,
  now: number,
) {
  if (lastLocal !== undefined && now - lastLocal < 450) return false;
  return previous?.widgetId !== next.widgetId || previous.scrollRatio !== next.scrollRatio;
}

export function peerInfo(id: string, name: string, activity: string, p?: RustPeerPresence): PeerInfo {
  const color = p?.color ?? deterministicPeerColor(id);
  return {
    id, name, color,
    initials: (Array.from(name)[0] ?? "?").toUpperCase(),
    avatarBg: peerAvatarGradient(color),
    hasCursor: Boolean(p),
    worldX: p?.world_x ?? 0,
    worldY: p?.world_y ?? 0,
    viewCx: p?.view_cx,
    viewCy: p?.view_cy,
    viewZoom: p?.view_zoom_permille && p.view_zoom_permille > 0 ? p.view_zoom_permille / 1000 : undefined,
    activeWidgetId: p?.active_widget_id ?? undefined,
    activity: p?.label || activity,
  };
}

export function scrollPresence(p: RustPeerPresence): WidgetScrollPresence | null {
  if (!p.active_widget_id) return null;
  return {
    peerId: p.node_id,
    peerName: p.user_name,
    color: p.color,
    widgetId: p.active_widget_id,
    scrollRatio: p.scroll_permille / 10000,
    label: p.label || `${p.user_name} · L${p.top_line}`,
  };
}

export function participantSnapshot(
  selfId: string,
  nodes: RustBackendStatus["peers"],
  presences: RustPeerPresence[],
  activity: string,
) {
  const participants = new Map<string, PeerInfo>();
  const scroll: WidgetScrollPresence[] = [];
  for (const p of presences) {
    if (p.node_id === selfId) continue;
    participants.set(p.node_id, peerInfo(p.node_id, p.user_name, activity, p));
    const badge = scrollPresence(p);
    if (badge) scroll.push(badge);
  }
  for (const node of nodes) {
    if (node.node_id !== selfId && !participants.has(node.node_id)) {
      participants.set(node.node_id, peerInfo(node.node_id, node.user_name, activity));
    }
  }
  return { peers: [...participants.values()], scroll };
}
