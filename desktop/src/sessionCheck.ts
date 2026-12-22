import { sessionRequest, SessionError, type Cashier } from "./session.ts";

export type SessionOutcome =
  | { state: "ok"; user: Cashier | null }
  | { state: "error"; kind: "500" | "403" }
  | { state: "notice"; message: string; retry: boolean };

/** 登入狀態檢查的結果分類。只有真的收到 5xx／403 回應才顯示錯誤頁；連不上與 401 留在登入頁。 */
export async function checkSession(request = sessionRequest): Promise<SessionOutcome> {
  try {
    return { state: "ok", user: (await request("/pos-session")).user ?? null };
  } catch (cause) {
    const status = cause instanceof SessionError ? cause.status : null;
    if (status === 403) return { state: "error", kind: "403" };
    if (status !== null && status >= 500) return { state: "error", kind: "500" };
    if (status === 401) return { state: "notice", message: "登入已失效，請重新登入。", retry: false };
    if (status === 0) return { state: "notice", message: "連不上伺服器，無法確認登入狀態。請確認網路與服務已啟動，再重新確認。", retry: true };
    return { state: "notice", message: "無法確認登入狀態，請稍後重新確認。", retry: true };
  }
}
