import { receiptsToAdd } from "./backups";
import { validateReceipt, type Receipt } from "./checkout";
import type { Upload } from "./uploads";
function openDatabase(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open("pocketpos-local-checkout", 2);
    request.onupgradeneeded = (event) => {
      if (event.oldVersion < 1) request.result.createObjectStore("receipts", { keyPath: "id" });
      if (event.oldVersion < 2) request.result.createObjectStore("uploads", { keyPath: "receiptId" });
    };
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
/** 交易與待上傳標記一起寫入，不會只存到其中一個。 */
export async function saveReceipt(receipt: Receipt, upload?: Upload): Promise<void> {
  const valid = validateReceipt(receipt);
  const db = await openDatabase();
  try {
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction(["receipts", "uploads"], "readwrite");
      tx.objectStore("receipts").add(valid);
      if (upload) tx.objectStore("uploads").add(upload);
      tx.oncomplete = () => resolve();
      tx.onabort = () => reject(new Error("交易未儲存，請保留購物車並重試。"));
      tx.onerror = () => reject(new Error("交易未儲存，請保留購物車並重試。"));
    });
  } finally {
    db.close();
  }
}

export async function readUploads(): Promise<Upload[]> {
  const db = await openDatabase();
  try {
    return await new Promise<Upload[]>((resolve, reject) => {
      const tx = db.transaction("uploads", "readonly");
      const request = tx.objectStore("uploads").getAll();
      tx.oncomplete = () => resolve(request.result);
      tx.onabort = tx.onerror = () => reject(new Error("讀取上傳狀態失敗。"));
    });
  } finally { db.close(); }
}
export async function saveUpload(upload: Upload): Promise<void> {
  const db = await openDatabase();
  try {
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction("uploads", "readwrite");
      tx.objectStore("uploads").put(upload);
      tx.oncomplete = () => resolve();
      tx.onabort = tx.onerror = () => reject(new Error("上傳狀態未儲存。"));
    });
  } finally { db.close(); }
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
