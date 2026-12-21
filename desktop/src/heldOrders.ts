import { totalOf, type CartLine } from './checkout.ts';
export type HeldOrder = { id: string; createdAt: string; lines: CartLine[] };
export function validateHeldOrder(value: unknown): HeldOrder {
  if (!value || typeof value !== 'object') throw new Error('掛單資料格式不正確。');
  const row = value as HeldOrder;
  if (typeof row.id !== 'string' || !row.id || typeof row.createdAt !== 'string' || !Number.isFinite(Date.parse(row.createdAt)) || !Array.isArray(row.lines)) throw new Error('掛單資料格式不正確。');
  totalOf(row.lines);
  return { id: row.id, createdAt: row.createdAt, lines: row.lines.map(({ id, name, price, quantity }) => ({ id, name, price, quantity })) };
}
export function assertEmptyCart(lines: CartLine[]) {
  if (lines.length) throw new Error('目前帳單有商品，請先結帳或掛單，再取回掛單。');
}
export function pendingHeldNotice(count: number): string {
  return count ? `還有 ${count} 筆掛單未結，交班前請去結帳或取消。` : '掛單已處理';
}
function openDatabase(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open('pocketpos-held-orders', 1);
    request.onupgradeneeded = () => request.result.createObjectStore('orders', { keyPath: 'id' });
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(new Error('無法開啟本機掛單資料庫。'));
    request.onblocked = () => reject(new Error('請關閉其他 PocketPOS 分頁後重試。'));
  });
}
export async function readHeldOrders(): Promise<HeldOrder[]> {
  const db = await openDatabase();
  try {
    const rows = await new Promise<unknown[]>((resolve, reject) => {
      const tx = db.transaction('orders', 'readonly');
      const request = tx.objectStore('orders').getAll();
      tx.oncomplete = () => resolve(request.result);
      tx.onabort = tx.onerror = () => reject(new Error('讀取掛單失敗，請重試。'));
    });
    return rows.map(validateHeldOrder).sort((a, b) => b.createdAt.localeCompare(a.createdAt));
  } finally { db.close(); }
}
export async function saveHeldOrder(order: HeldOrder): Promise<void> {
  const valid = validateHeldOrder(order);
  const db = await openDatabase();
  try {
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction('orders', 'readwrite');
      tx.objectStore('orders').add(valid);
      tx.oncomplete = () => resolve();
      tx.onabort = tx.onerror = () => reject(new Error('掛單未儲存，請保留目前帳單並重試。'));
    });
  } finally { db.close(); }
}
export async function takeHeldOrder(id: string): Promise<HeldOrder> {
  const db = await openDatabase();
  try {
    return await new Promise<HeldOrder>((resolve, reject) => {
      const tx = db.transaction('orders', 'readwrite');
      const store = tx.objectStore('orders');
      const request = store.get(id);
      let row: HeldOrder;
      let failure: unknown;
      request.onsuccess = () => {
        try { row = validateHeldOrder(request.result); store.delete(id); }
        catch { failure = new Error('掛單不存在或資料不正確，請重新載入清單。'); tx.abort(); }
      };
      tx.oncomplete = () => resolve(row);
      tx.onabort = tx.onerror = () => reject(failure ?? new Error('掛單未移除，請重試。'));
    });
  } finally { db.close(); }
}
