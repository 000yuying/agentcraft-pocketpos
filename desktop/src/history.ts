import { SessionError } from "./session.ts";

export type ServerTransaction = {
  id: number;
  receipt_id: string;
  shift_id: number | null;
  payment_method: "cash" | "card" | "mobile";
  total: number;
  paid: number;
  change: number;
  lines: { id: string; name: string; price: number; quantity: number }[];
  cashier: { id: number; name: string };
  sold_at: string;
  created_at: string;
  refund: { amount: number; approved_by: { id: number; name: string }; refunded_at: string; shift_id: number | null } | null;
};
export const historyFilters = [
  { key: "all", label: "全部" },
  { key: "cash", label: "現金" },
  { key: "card_or_mobile", label: "刷卡與行動支付" },
  { key: "refunded", label: "已退款" },
] as const;
export type HistoryFilter = (typeof historyFilters)[number]["key"];
export const methodLabels = { cash: "現金", card: "信用卡", mobile: "行動支付" } as const;

export function historyPath(search: string, filter: HistoryFilter, page: number): string {
  // 金額常連同符號一起輸入，例如 $1,050。
  const text = search.trim();
  const amount = text.replace(/^\$|,/g, "");
  return `/pos-transactions?${new URLSearchParams({ q: /^\d+$/.test(amount) ? amount : text, filter, page: String(page) })}`;
}
/** 交易編號很長，畫面顯示前 8 碼；搜尋也支援開頭字串。 */
export const shortId = (id: string) => id.slice(0, 8).toUpperCase();

export function refundFailure(cause: unknown): string {
  const status = cause instanceof SessionError ? cause.status : 0;
  if (!status) return "連不上伺服器，無法確認是否已退款。恢復連線後用同一位店長再按一次，不會重複退款。";
  if (status === 422) return "店長帳號或密碼不正確。";
  if (status === 409) return "這筆交易先前已經退款，請勿再退現金。";
  if (status === 429) return "嘗試過於頻繁，請等一分鐘再試。";
  if (status === 401 || status === 419) return "登入已過期，請重新登入後再試。";
  return `伺服器沒有完成退款（HTTP ${status}），請稍後再試。`;
}
