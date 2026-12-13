export interface Cashier { id: number; name: string; role: "manager" | "cashier" }
export async function sessionRequest(path: string, method = "GET", body?: object) {
  const token = document.cookie.split("; ").find(row => row.startsWith("XSRF-TOKEN="))?.slice(11);
  const response = await fetch(path, {
    method, credentials: "same-origin", cache: "no-store",
    headers: { Accept: "application/json", "Content-Type": "application/json", ...(token ? { "X-XSRF-TOKEN": decodeURIComponent(token) } : {}) },
    ...(body ? { body: JSON.stringify(body) } : {}),
  });
  if (!response.ok) {
    const messages: Record<number, string> = {
      401: method === "POST" ? "登入失敗，請確認帳號與密碼。" : "請重新登入。",
      403: "權限不足，僅店長可操作。",
      419: "登入頁已過期，請重新整理後再試。",
      422: "請確認帳號與密碼的輸入格式。",
      429: "嘗試過於頻繁，請稍後再試。",
    };
    throw new Error(messages[response.status] ?? `本機服務回應異常（HTTP ${response.status}）。`);
  }
  return response.json();
}
