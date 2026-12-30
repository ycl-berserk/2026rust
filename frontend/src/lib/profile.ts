import { renameNode, getBridgeBaseUrl, type RustBackendStatus } from "./bridge";
import { generateUuid } from "./platform";
import type { RoomInfo } from "../types/workspace";

const guestKey = "tcanvas.guestId";
const nameKey = (guest: boolean) => guest ? "tcanvas.guestName" : "tcanvas.nodeName";

function read(key: string) {
  try { return localStorage.getItem(key); } catch { return null; }
}

function remember(key: string, value: string) {
  try { localStorage.setItem(key, value); } catch { /* Private browsing. */ }
}

export function validName(value: string) {
  const length = Array.from(value.trim()).length;
  return length > 0 && length <= 24 && !/\p{Cc}/u.test(value);
}

export async function saveName(isGuest: boolean, value: string) {
  const name = value.trim();
  if (!validName(name)) return false;
  if (!isGuest && !(await renameNode(name))) return false;
  remember(nameKey(isGuest), name);
  return true;
}

let browserId: string | undefined;

export async function resolveProfile(status: RustBackendStatus) {
  const host = new URL(getBridgeBaseUrl()).hostname;
  const isGuest = !status.is_local ||
    !["localhost", "127.0.0.1", "[::1]"].includes(host) ||
    new URLSearchParams(window.location.search).get("guest") === "1";
  const saved = read(nameKey(isGuest)) ?? "";
  const remembered = validName(saved) ? saved : "";
  if (isGuest) {
    browserId ??= read(guestKey) || generateUuid();
    remember(guestKey, browserId);
    return { isGuest, nodeId: `web:${browserId}`, userName: remembered };
  }

  // Explicit --name and edits from other local tabs take precedence over storage.
  let userName = status.name_set ? status.user_name : "";
  if (!userName && remembered && await renameNode(remembered)) userName = remembered;
  return { isGuest, nodeId: status.node_id, userName };
}

export function guestAuthor(room: RoomInfo) {
  if (!room.isGuest) return undefined;
  return { id: room.nodeId.slice("web:".length), name: room.userName };
}
