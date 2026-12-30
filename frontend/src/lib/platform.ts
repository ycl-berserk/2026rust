export function isMacPlatform(): boolean {
  if (typeof navigator === "undefined") return false;
  const ua = navigator.userAgent || "";
  const plat = (navigator as unknown as { userAgentData?: { platform?: string } })
    .userAgentData?.platform || navigator.platform || "";
  return /mac|iphone|ipad|ipod/i.test(`${ua} ${plat}`);
}

export function detectClientOsLabel(): string {
  if (typeof navigator === "undefined") return "Web";
  const ua = navigator.userAgent || "";
  if (/HarmonyOS|OpenHarmony|HMSCore|Huawei/i.test(ua)) return "HarmonyOS";
  if (/iPad|iPhone|iPod/i.test(ua)) return "iPadOS / iOS";
  if (/Macintosh|Mac OS X/i.test(ua)) return "macOS";
  if (/Android/i.test(ua)) return "Android";
  if (/Windows/i.test(ua)) return "Windows";
  if (/Linux/i.test(ua)) return "Linux";
  return "Desktop";
}

export const IS_MAC = isMacPlatform();
export const MOD_PREFIX = IS_MAC ? "⌘" : "Ctrl+";
export const MOD_SHORT = IS_MAC ? "⌘" : "Ctrl ";

/** Only offer a runnable command for tokens that need no shell-specific quoting. */
export function roomArgs(token: string): string | null {
  return /^[\p{L}\p{N}_.-]+$/u.test(token) ? `--bind 127.0.0.1 --room=${token}` : null;
}

/**
 * Cryptographically-strong when available, with a safe RFC 4122 v4 fallback
 * for non-HTTPS LAN origins (`http://192.168.x.x:9528`) where `crypto.randomUUID`
 * is undefined in Chrome / Safari / HarmonyOS browsers.
 */
export function generateUuid(): string {
  if (
    typeof crypto !== "undefined" &&
    typeof crypto.randomUUID === "function"
  ) {
    return crypto.randomUUID();
  }
  const bytes = new Uint8Array(16);
  if (typeof crypto !== "undefined" && typeof crypto.getRandomValues === "function") {
    crypto.getRandomValues(bytes);
  } else {
    for (let i = 0; i < 16; i++) {
      bytes[i] = Math.floor(Math.random() * 256);
    }
  }
  bytes[6] = (bytes[6] & 0x0f) | 0x40;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

/**
 * Clipboard copy that works on HTTPS, localhost, AND plain HTTP LAN origins
 * across Windows, macOS Safari, Linux, and Huawei HarmonyOS browsers.
 */
export async function copyTextSafe(text: string): Promise<boolean> {
  if (
    typeof navigator !== "undefined" &&
    navigator.clipboard &&
    typeof navigator.clipboard.writeText === "function"
  ) {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      // Fall through to execCommand fallback
    }
  }
  try {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    ta.style.left = "-9999px";
    (document.querySelector("dialog[open]") ?? document.body).appendChild(ta);
    try {
      ta.select();
      return document.execCommand("copy");
    } finally {
      ta.remove();
    }
  } catch {
    return false;
  }
}
