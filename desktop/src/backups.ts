import { validateReceipt, type Receipt } from "./checkout.ts";
export function readBackup(text: string): Receipt[] {
  if (new TextEncoder().encode(text).length > 5 * 1024 * 1024) throw new Error("備份超過 5 MiB。");
  let value;
  try { value = JSON.parse(text); } catch { throw new Error("備份不是有效的 JSON。"); }
  if (value?.format !== "pocketpos-receipts" || value.version !== 1 || !Array.isArray(value.receipts) || value.receipts.length > 10000) throw new Error("不支援此備份格式或交易筆數。");
  const rows: Receipt[] = value.receipts.map(validateReceipt);
  if (new Set(rows.map(row => row.id)).size !== rows.length) throw new Error("備份包含重複交易編號。");
  return rows;
}
export function writeBackup(receipts: Receipt[]): string {
  return JSON.stringify({ format: "pocketpos-receipts", version: 1, receipts: receipts.map(validateReceipt) }, null, 2);
}
export function receiptsToAdd(existing: Receipt[], incoming: Receipt[]): Receipt[] {
  const byId = new Map(existing.map(row => [row.id, validateReceipt(row)]));
  const added: Receipt[] = [];
  for (const row of incoming.map(validateReceipt)) {
    const saved = byId.get(row.id);
    if (saved && JSON.stringify(saved) !== JSON.stringify(row)) throw new Error("交易編號內容衝突，整批還原取消，既有紀錄未變更。");
    if (!saved) { added.push(row); byId.set(row.id, row); }
  }
  return added;
}
