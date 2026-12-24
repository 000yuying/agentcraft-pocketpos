import { denominations } from "./cashCount.ts";

type Total = { count: number; total: number };
export type CurrentShift = {
  id: number;
  opening_cash: number;
  opened_at: string;
  sales: { cash: Total; card: Total; mobile: Total };
  cash_refunds: number;
  cash_net: number;
  expected_cash: number;
};
export type ShiftResult = {
  shift_id: number;
  closed_at: string;
  reconciliation: { opening_cash: number; expected_cash: number; counted_cash: number; difference: number; difference_reason: string | null };
};
export const differenceReasons = ["找錯錢", "退款未登錄", "零用金支出", "其他"] as const;

/** 開班零用金：非負整數；不合規則回傳 null。 */
export function openingCash(value: string): number | null {
  const amount = /^\d+$/.test(value.trim()) ? Number(value) : NaN;
  return Number.isSafeInteger(amount) ? amount : null;
}
export function salesTotal(shift: CurrentShift): Total {
  const rows = Object.values(shift.sales);
  return { count: rows.reduce((sum, row) => sum + row.count, 0), total: rows.reduce((sum, row) => sum + row.total, 0) };
}
/** 只送有數量的面額；counts 須先通過 countCash。 */
export function countedDenominations(counts: readonly string[]) {
  return denominations
    .map((denomination, index) => ({ denomination, quantity: Number(counts[index]) }))
    .filter((row) => row.quantity > 0);
}
export function differenceNote(difference: number): string {
  if (!difference) return "帳實相符";
  return difference > 0 ? "現金多出" : "現金短少";
}
/** 日結前必須先處理的事項；全部清空才能確認。 */
export function closeBlockers(state: { online: boolean; pending: number; held: number }) {
  const rows: { key: "offline" | "pending" | "held"; text: string }[] = [];
  if (!state.online) rows.push({ key: "offline", text: "目前離線，恢復連線後才能日結。" });
  if (state.pending) rows.push({ key: "pending", text: `還有 ${state.pending} 筆交易待上傳，應有現金尚未包含這些交易。` });
  if (state.held) rows.push({ key: "held", text: `還有 ${state.held} 筆掛單未處理，請先結帳或取消。` });
  return rows;
}
