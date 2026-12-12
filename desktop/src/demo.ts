export interface Demo {
  reset_minutes: number;
  accounts: { email: string; role: "manager" | "cashier"; label: string }[];
  password: string | null;
}

export async function loadDemo(): Promise<Demo | null> {
  try {
    const response = await fetch("/api/demo", { credentials: "same-origin", cache: "no-store", signal: AbortSignal.timeout(5000) });
    if (!response.ok) return null;
    const value = await response.json();
    if (!Number.isInteger(value.reset_minutes) || value.reset_minutes <= 0 ||
      !(value.password === null || typeof value.password === "string") ||
      !Array.isArray(value.accounts) || value.accounts.length !== 2 ||
      !value.accounts.every((item: Demo["accounts"][number]) => item && typeof item.email === "string" &&
        typeof item.label === "string" && ["manager", "cashier"].includes(item.role))) return null;
    return value;
  } catch { return null; }
}
