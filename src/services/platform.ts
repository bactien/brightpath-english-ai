/** Runtime detection helpers for Tauri Desktop/Mobile containers vs Mobile Web / PWA browsers. */

export function isTauriRuntime(): boolean {
  if (typeof window === "undefined") return false;
  const w = window as unknown as Record<string, unknown>;
  return Boolean(w.__TAURI_INTERNALS__ || w.__TAURI__);
}

export function isStandalonePwa(): boolean {
  if (typeof window === "undefined") return false;
  const nav = window.navigator as Navigator & { standalone?: boolean };
  const displayStandalone =
    typeof window.matchMedia === "function" &&
    window.matchMedia("(display-mode: standalone)").matches;
  return Boolean(nav.standalone || displayStandalone);
}

export type RuntimeLabel = "desktop-tauri" | "mobile-pwa" | "web-browser";

export function getRuntimeLabel(): RuntimeLabel {
  if (isTauriRuntime()) return "desktop-tauri";
  if (isStandalonePwa()) return "mobile-pwa";
  return "web-browser";
}

