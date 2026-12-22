// 客顯螢幕與收銀台的同步。只傳送顧客本來就該看到的欄位，不含員工、交易編號或本機紀錄。
import { onUnmounted, watch } from "vue";
import type { CartLine, Receipt } from "./checkout";
import type { PaymentMethod } from "./payment";

export const CHANNEL_NAME = "pocketpos-customer-display";
export const DONE_MS = 15_000; // 完成畫面停留時間，之後回到待機。
export const TIMEOUT_MS = 6_000; // 超過此時間沒收到收銀台回應就清空畫面。

export type DisplayLine = { id: string; name: string; price: number; quantity: number };
export type DisplayState =
  | { stage: "idle" }
  | { stage: "order"; lines: DisplayLine[]; total: number }
  | { stage: "pay"; total: number; paid: number }
  | { stage: "done"; total: number; paid: number; change: number; expiresAt: number };
export type CashierInput = {
  signedIn: boolean; cart: CartLine[]; paid: string; method: PaymentMethod; receipt: Receipt | null;
};
type Message =
  | { type: "hello" }
  | { type: "bye"; source: string }
  | { type: "state"; source: string; changedAt: number; state: DisplayState };
export type Channel = {
  postMessage(message: unknown): void;
  onmessage: ((event: any) => void) | null;
  close(): void;
};

const idle: DisplayState = { stage: "idle" };
const sum = (lines: DisplayLine[]) => lines.reduce((total, line) => total + line.price * line.quantity, 0);
const onlyLines = (lines: DisplayLine[]) => lines.map(({ id, name, price, quantity }) => ({ id, name, price, quantity }));

export function buildDisplayState(input: CashierInput, now: number): DisplayState {
  if (!input.signedIn) return idle;
  if (input.cart.length) {
    const total = sum(input.cart);
    const paid = /^\d+$/.test(input.paid) ? Number(input.paid) : 0;
    if (input.method === "cash" && paid > 0) return { stage: "pay", total, paid };
    return { stage: "order", lines: onlyLines(input.cart), total };
  }
  if (input.receipt) {
    const { total, paid, change, createdAt } = input.receipt;
    const expiresAt = Date.parse(createdAt) + DONE_MS;
    if (now < expiresAt) return { stage: "done", total, paid, change, expiresAt };
  }
  return idle;
}

// 收到的資料逐欄重建；格式不符一律回待機，多餘欄位丟棄。
export function cleanState(value: any, now: number): DisplayState {
  const amount = (n: unknown) => Number.isSafeInteger(n) && (n as number) >= 0;
  if (value?.stage === "order" && Array.isArray(value.lines) && value.lines.length && amount(value.total) &&
    value.lines.every((l: any) => typeof l?.id === "string" && typeof l.name === "string" && amount(l.price) && amount(l.quantity)))
    return { stage: "order", lines: onlyLines(value.lines), total: value.total };
  if (value?.stage === "pay" && amount(value.total) && amount(value.paid))
    return { stage: "pay", total: value.total, paid: value.paid };
  if (value?.stage === "done" && amount(value.total) && amount(value.paid) && amount(value.change) && now < value.expiresAt)
    return { stage: "done", total: value.total, paid: value.paid, change: value.change, expiresAt: value.expiresAt };
  return idle;
}

// 收銀台端：狀態改變時推送；客顯詢問時回覆。未曾登入的分頁（例如登入頁）保持沉默。
export function createPublisher(channel: Channel, read: () => CashierInput, source: string, clock = Date.now) {
  let active = false, changedAt = 0, last = JSON.stringify(idle), stalePaid = "";
  function current(): DisplayState {
    const input = read();
    // 帳單清空後殘留的實收金額屬於上一筆，不帶給下一位顧客。
    if (!input.cart.length) stalePaid = input.paid;
    else if (input.paid !== stalePaid) stalePaid = "";
    return buildDisplayState(stalePaid ? { ...input, paid: "" } : input, clock());
  }
  function send(changed: boolean) {
    const signedIn = read().signedIn;
    if (!signedIn && !active) return;
    const state = current(), text = JSON.stringify(state);
    if (changed && text !== last) changedAt = clock();
    last = text;
    channel.postMessage({ type: "state", source, changedAt, state });
    active = signedIn;
  }
  channel.onmessage = ({ data }) => { if (data?.type === "hello") send(false); };
  return {
    publish: () => send(true),
    bye: () => channel.postMessage({ type: "bye", source }),
    close: () => channel.close(),
  };
}

// 客顯端：只接收。多個收銀分頁時，以最近有操作的那一個為準。
export function createReceiver(channel: Channel, onState: (state: DisplayState, connected: boolean) => void, clock = Date.now) {
  let current: { source: string; changedAt: number; seenAt: number } | null = null;
  function reset() { current = null; onState(idle, false); }
  channel.onmessage = ({ data }) => {
    const message = data as Message;
    if (message?.type === "bye") { if (message.source === current?.source) reset(); return; }
    if (message?.type !== "state" || typeof message.source !== "string") return;
    if (current && message.source !== current.source && !(message.changedAt > current.changedAt)) return;
    current = { source: message.source, changedAt: message.changedAt, seenAt: clock() };
    onState(cleanState(message.state, clock()), true);
  };
  return {
    tick() {
      if (current && clock() - current.seenAt > TIMEOUT_MS) reset();
      channel.postMessage({ type: "hello" });
    },
    close: () => channel.close(),
  };
}

export function publishCustomerDisplay(read: () => CashierInput) {
  if (typeof BroadcastChannel === "undefined") return;
  const publisher = createPublisher(new BroadcastChannel(CHANNEL_NAME), read, crypto.randomUUID());
  watch(() => JSON.stringify(read()), () => publisher.publish());
  window.addEventListener("pagehide", publisher.bye);
  onUnmounted(() => { window.removeEventListener("pagehide", publisher.bye); publisher.bye(); publisher.close(); });
}
