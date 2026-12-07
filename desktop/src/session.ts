export interface Cashier { id: number; name: string; role: "manager" | "cashier" }
export async function sessionRequest(path: string, method = "GET", body?: object) {
  const token = document.cookie.split("; ").find(row => row.startsWith("XSRF-TOKEN="))?.slice(11);
  const response = await fetch(path, {
    method, credentials: "same-origin", cache: "no-store",
    headers: { Accept: "application/json", "Content-Type": "application/json", ...(token ? { "X-XSRF-TOKEN": decodeURIComponent(token) } : {}) },
    ...(body ? { body: JSON.stringify(body) } : {}),
  });
  if (!response.ok) throw new Error(response.status === 429 ? "嘗試過於頻繁，請稍後再試。" : response.status === 403 ? "權限不足，僅店長可操作。" : "無法完成驗證，請確認帳密及本機後端連線。");
  return response.json();
}
