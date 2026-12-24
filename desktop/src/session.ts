export type Role = "owner" | "manager" | "cashier";
export interface Cashier { id: number; name: string; email: string; role: Role }
export const roleLabels: Record<Role, string> = { owner: "老闆", manager: "店長", cashier: "收銀員" };
/** status 為 0 代表連不上服務（沒有收到任何回應），不可當成伺服器錯誤。 */
export class SessionError extends Error {
  readonly status: number;
  constructor(status: number, message: string) { super(message); this.status = status; }
}
let expectedUser: number | null = null;
/** 記住畫面上的使用者。同一瀏覽器的其他分頁換人登入後，後端會拒絕這個分頁的請求，不會記到別人名下。 */
export function expectUser(id: number | null) { expectedUser = id; }
export async function sessionRequest(path: string, method = "GET", body?: object) {
  const token = document.cookie.split("; ").find(row => row.startsWith("XSRF-TOKEN="))?.slice(11);
  const response = await fetch(path, {
    method, credentials: "same-origin", cache: "no-store", signal: AbortSignal.timeout(15000),
    headers: { Accept: "application/json", "Content-Type": "application/json", ...(expectedUser !== null && path !== "/pos-session" ? { "X-Pos-User": String(expectedUser) } : {}), ...(token ? { "X-XSRF-TOKEN": decodeURIComponent(token) } : {}) },
    ...(body ? { body: JSON.stringify(body) } : {}),
  }).catch(() => { throw new SessionError(0, "連不上服務，請確認網路後再試。"); });
  if (!response.ok) {
    const messages: Record<number, string> = {
      401: method === "POST" ? "登入失敗，請確認帳號與密碼。" : "請重新登入。",
      403: "權限不足，僅店長可操作。",
      419: "登入頁已過期，請重新整理後再試。",
      422: "請確認帳號與密碼的輸入格式。",
      429: "嘗試過於頻繁，請稍後再試。",
    };
    throw new SessionError(response.status, messages[response.status] ?? `本機服務回應異常（HTTP ${response.status}）。`);
  }
  return response.json();
}
