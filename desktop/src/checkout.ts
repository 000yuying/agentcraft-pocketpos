export type Product = { id: string; name: string; price: number };
export type CartLine = Product & { quantity: number };
export type Receipt = {
  id: string;
  createdAt: string;
  lines: CartLine[];
  total: number;
  paid: number;
  change: number;
  syncStatus: "local-only";
};
export const products: Product[] = [
  { id: "coffee", name: "示範美式咖啡", price: 65 },
  { id: "tea", name: "示範紅茶", price: 35 },
  { id: "sandwich", name: "示範三明治", price: 80 },
];
export function totalOf(lines: CartLine[]): number {
  if (!lines.length) throw new Error("請先加入商品。");
  const ids = new Set<string>();
  let total = 0;
  for (const line of lines) {
    if (
      !line ||
      typeof line.id !== "string" ||
      !line.id ||
      typeof line.name !== "string" ||
      !line.name ||
      ids.has(line.id) ||
      !Number.isSafeInteger(line.price) ||
      line.price < 0 ||
      !Number.isSafeInteger(line.quantity) ||
      line.quantity < 1 ||
      line.quantity > 99
    )
      throw new Error("商品或數量不正確。");
    ids.add(line.id);
    total += line.price * line.quantity;
    if (!Number.isSafeInteger(total))
      throw new Error("交易金額超出可處理範圍。");
  }
  return total;
}
export function makeReceipt(
  lines: CartLine[],
  paid: number,
  id: string,
  createdAt: string
): Receipt {
  const total = totalOf(lines);
  if (
    typeof id !== "string" ||
    !id ||
    typeof createdAt !== "string" ||
    !Number.isFinite(Date.parse(createdAt))
  )
    throw new Error("交易識別或日期不正確。");
  if (!Number.isSafeInteger(paid) || paid < total)
    throw new Error("實收金額須為足額的整數新臺幣。");
  return {
    id,
    createdAt,
    lines: lines.map((line) => ({ ...line })),
    total,
    paid,
    change: paid - total,
    syncStatus: "local-only",
  };
}
export function validateReceipt(value: unknown): Receipt {
  if (!value || typeof value !== "object")
    throw new Error("交易資料格式不正確。");
  const item = value as Receipt;
  if (!Array.isArray(item.lines) || item.syncStatus !== "local-only")
    throw new Error("交易資料格式不正確。");
  const expected = makeReceipt(item.lines, item.paid, item.id, item.createdAt);
  if (expected.total !== item.total || expected.change !== item.change)
    throw new Error("交易金額核對失敗。");
  return expected;
}
