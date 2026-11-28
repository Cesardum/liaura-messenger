import { invoke } from "@tauri-apps/api/core";

export interface LicenseState {
  key: string;
  plan: "free" | "monthly" | "annual";
  expiresAt: number;
  lastCheckedAt: number;
  signature?: string;
}

const STORAGE_KEY = "liaura_license_v1";
const VERIFY_URL = "https://liaura.serviupedidos.com.br/api/messenger/verify-license";

export function getStoredLicense(): LicenseState | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as LicenseState;
    if (!parsed?.key || !parsed?.expiresAt) return null;
    if (Date.now() > parsed.expiresAt) {
      localStorage.removeItem(STORAGE_KEY);
      return null;
    }
    return parsed;
  } catch {
    return null;
  }
}

export function isProActive(): boolean {
  const lic = getStoredLicense();
  return Boolean(lic && lic.expiresAt > Date.now());
}

export function clearLicense(): void {
  localStorage.removeItem(STORAGE_KEY);
}

export async function activateLicenseKey(keyRaw: string): Promise<{ ok: boolean; state?: LicenseState; error?: string }> {
  const key = keyRaw.trim().toUpperCase();
  if (!/^LIA-[A-Z0-9]{4}-[A-Z0-9]{4}-[A-Z0-9]{4}$/.test(key)) {
    return { ok: false, error: "Formato inválido. Use LIA-XXXX-XXXX-XXXX." };
  }
  try {
    const res = await fetch(`${VERIFY_URL}?key=${encodeURIComponent(key)}`);
    const data = await res.json();
    if (!res.ok || !data?.valid) {
      clearLicense();
      return { ok: false, error: "Licença inválida ou expirada." };
    }
    const state: LicenseState = {
      key,
      plan: data.plan || "monthly",
      expiresAt: Number(data.expiresAt),
      lastCheckedAt: Date.now(),
      signature: data.signature || "",
    };
    localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
    return { ok: true, state };
  } catch {
    return { ok: false, error: "Erro de conexão ao verificar licença." };
  }
}

export async function revalidateLicenseInBackground(): Promise<boolean> {
  const current = getStoredLicense();
  if (!current) return false;
  try {
    const res = await fetch(`${VERIFY_URL}?key=${encodeURIComponent(current.key)}`);
    if (!res.ok) return isProActive();
    const data = await res.json();
    if (!data?.valid || Date.now() > Number(data.expiresAt || 0)) {
      clearLicense();
      return false;
    }
    localStorage.setItem(
      STORAGE_KEY,
      JSON.stringify({
        ...current,
        plan: data.plan || current.plan,
        expiresAt: Number(data.expiresAt),
        lastCheckedAt: Date.now(),
        signature: data.signature || current.signature || "",
      })
    );
    return true;
  } catch {
    try {
      const ok = await invoke<boolean>("verify_offline_license_receipt", {
        key: current.key,
        plan: current.plan,
        expiresAt: current.expiresAt,
        signature: current.signature || "",
        lastCheckedAt: current.lastCheckedAt,
      });
      if (!ok) clearLicense();
      return ok;
    } catch {
      return isProActive();
    }
  }
}
