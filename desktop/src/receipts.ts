import { receiptsToAdd } from "./backups";
import { validateReceipt, type Receipt } from "./checkout";
function openDatabase(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open("pocketpos-local-checkout", 1);
    request.onupgradeneeded = () =>
      request.result.createObjectStore("receipts", { keyPath: "id" });
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(new Error("無法開啟本機交易資料庫。"));
    request.onblocked = () =>
      reject(new Error("請關閉其他 PocketPOS 分頁後重試。"));
  });
}
export async function readReceipts(): Promise<Receipt[]> {
  const db = await openDatabase();
  try {
    const rows = await new Promise<unknown[]>((resolve, reject) => {
      const tx = db.transaction("receipts", "readonly");
      const request = tx.objectStore("receipts").getAll();
      tx.oncomplete = () => resolve(request.result);
      tx.onabort = () => reject(new Error("讀取交易失敗，未覆寫既有資料。"));
      tx.onerror = () => reject(new Error("讀取交易失敗。"));
    });
    return rows
      .map(validateReceipt)
      .sort((a, b) => b.createdAt.localeCompare(a.createdAt));
  } finally {
    db.close();
  }
}
export async function saveReceipt(receipt: Receipt): Promise<void> {
  const valid = validateReceipt(receipt);
  const db = await openDatabase();
  try {
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction("receipts", "readwrite");
      tx.objectStore("receipts").add(valid);
      tx.oncomplete = () => resolve();
      tx.onabort = () => reject(new Error("交易未儲存，請保留購物車並重試。"));
      tx.onerror = () => reject(new Error("交易未儲存，請保留購物車並重試。"));
    });
  } finally {
    db.close();
  }
}

export async function restoreReceipts(receipts: Receipt[]): Promise<number> {
  const incoming = receipts.map(validateReceipt);
  const db = await openDatabase();
  try {
    return await new Promise<number>((resolve, reject) => {
      const tx = db.transaction("receipts", "readwrite");
      const store = tx.objectStore("receipts");
      let added = 0;
      let failure: unknown;
      const request = store.getAll();
      request.onsuccess = () => {
        try {
          const rows = receiptsToAdd(request.result, incoming);
          for (const row of rows) store.add(row);
          added = rows.length;
        } catch (cause) { failure = cause; tx.abort(); }
      };
      tx.oncomplete = () => resolve(added);
      tx.onabort = () => reject(failure ?? new Error("還原失敗，既有紀錄未變更。"));
      tx.onerror = () => reject(new Error("還原失敗，既有紀錄未變更。"));
    });
  } finally { db.close(); }
}
