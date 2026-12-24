import type { Receipt } from "./checkout.ts";
import { SessionError } from "./session.ts";

/** 每筆交易的上傳狀態，與交易本身分開保存；沒有紀錄的是改版前或由備份還原的交易，不自動上傳。 */
export type Upload = {
  receiptId: string;
  /** 結帳者的登入帳號。後端以登入者認定收銀員，只能由同一個帳號補傳。 */
  account: string;
  cashier: string;
  /** 結帳當時的班次；未開班則沒有。 */
  shiftId?: number;
  state: "pending" | "uploaded" | "rejected";
  reason?: string;
};
export type UploadStop = "connection" | "login" | null;

export function newUpload(receipt: Receipt, user: { email: string; name: string }, shiftId?: number): Upload {
  return { receiptId: receipt.id, account: user.email, cashier: user.name, state: "pending", ...(shiftId ? { shiftId } : {}) };
}

export function uploadBody(receipt: Receipt, shiftId?: number) {
  return {
    receipt_id: receipt.id,
    payment_method: "cash",
    paid: receipt.paid,
    lines: receipt.lines.map(({ id, name, price, quantity }) => ({ id, name, price, quantity })),
    sold_at: receipt.createdAt,
    ...(shiftId ? { shift_id: shiftId } : {}),
  };
}

const rejections: Record<number, string> = {
  403: "這個帳號沒有結帳權限，或班次不屬於這個帳號",
  404: "找不到這筆交易的班次",
  409: "班次已日結，或伺服器已有相同編號、內容不同的交易",
  422: "伺服器不接受這筆交易的內容",
};

/**
 * 依結帳先後逐筆上傳。後端以交易編號去除重複，中途斷線後重送不會多記一筆。
 * 連不上、限流或登入過期就停下來保留待上傳；後端明確拒絕的標示原因，繼續處理下一筆。
 */
export async function uploadPending(options: {
  account: string;
  receipts: Receipt[];
  uploads: Upload[];
  send: (body: ReturnType<typeof uploadBody>) => Promise<unknown>;
  save: (upload: Upload) => Promise<void>;
  /** 登出或換人後立即停止，避免記到別人名下。 */
  active: () => boolean;
}): Promise<UploadStop> {
  const { account, receipts, uploads, send, save, active } = options;
  const byId = new Map(receipts.map((row) => [row.id, row]));
  const queue = uploads
    .filter((row) => row.state === "pending" && row.account === account)
    .flatMap((upload) => {
      const receipt = byId.get(upload.receiptId);
      return receipt ? [{ upload, receipt }] : [];
    })
    .sort((a, b) => a.receipt.createdAt.localeCompare(b.receipt.createdAt));
  for (const { upload, receipt } of queue) {
    if (!active()) return null;
    try {
      await send(uploadBody(receipt, upload.shiftId));
    } catch (cause) {
      const status = cause instanceof SessionError ? cause.status : 0;
      if (status === 401 || status === 419) return "login";
      const reason = rejections[status];
      if (!reason) return "connection";
      await save({ ...upload, state: "rejected", reason });
      continue;
    }
    await save({ ...upload, state: "uploaded" });
  }
  return null;
}

export function uploadSummary(uploads: Upload[], account: string) {
  const pending = uploads.filter((row) => row.state === "pending");
  const others = pending.filter((row) => row.account !== account);
  return {
    pending: pending.length - others.length,
    rejected: uploads.filter((row) => row.state === "rejected").length,
    others: others.length,
    otherNames: [...new Set(others.map((row) => row.cashier))],
  };
}

export function uploadLabel(upload?: Upload): { text: string; tone: string } {
  if (!upload) return { text: "僅本機保存", tone: "local" };
  if (upload.state === "uploaded") return { text: "已上傳", tone: "uploaded" };
  if (upload.state === "rejected") return { text: `無法上傳：${upload.reason ?? "請洽店長"}`, tone: "rejected" };
  return { text: "待上傳", tone: "pending" };
}
