export type PaymentMethod = "cash" | "card" | "mobile";

export function keypadInput(paid: string, key: string): string {
  if (key === "⌫") return paid.slice(0, -1);
  if (!/^(?:\d|00)$/.test(key)) return paid;
  return (paid + key).replace(/^0+/, "").slice(0, 6);
}

export function availableMethod(method: PaymentMethod, online: boolean): PaymentMethod {
  return online ? method : "cash";
}

export function paymentOptions(online: boolean) {
  return ([['cash', '現金'], ['card', '信用卡'], ['mobile', '行動支付']] as const).map(([id, name]) => ({
    id, name, disabled: !online && id !== 'cash',
    hint: id === 'cash' ? '' : online ? '尚未開放' : '需連線',
  }));
}

export function changeState(total: number, paid: string, method: PaymentMethod) {
  if (method !== 'cash') return { label: '尚未開放', value: '—', tone: 'pending' };
  if (!total) return { label: '找零', value: '—', tone: 'pending' };
  if (!paid) return { label: '找零', value: '待輸入實收', tone: 'pending' };
  if (!/^\d+$/.test(paid) || !Number.isSafeInteger(Number(paid))) {
    return { label: '找零', value: '請輸入整數', tone: 'pending' };
  }
  const difference = Number(paid) - total;
  return difference >= 0
    ? { label: '✓ 找零', value: difference, tone: 'sufficient' }
    : { label: '✕ 還差', value: -difference, tone: 'insufficient' };
}
