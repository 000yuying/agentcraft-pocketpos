/** PIN 資料與送出邊界；現有後端尚無對應能力，不呼叫猜測的端點。 */
export interface PinEmployee { id: string; name: string; role: string }
export interface PinLoginData {
  available: boolean;
  storeName: string | null;
  registerName: string | null;
  employees: PinEmployee[];
}
export const pinUnavailableMessage = "PIN 登入尚未開放，請改用帳號密碼登入。";
export const pinLogin = {
  load(): PinLoginData {
    return { available: false, storeName: null, registerName: null, employees: [] };
  },
  async submit(_employeeId: string, _pin: string): Promise<never> {
    throw new Error(pinUnavailableMessage);
  },
};
export function editPin(pin: string, key: string): string {
  const current = pin.replace(/\D/g, "").slice(0, 4);
  if (key === "Backspace") return current.slice(0, -1);
  if (key === "Clear") return "";
  return /^\d$/.test(key) ? (current + key).slice(0, 4) : current;
}
export interface PinFailure { message: string; remainingAttempts: number | null; lockedUntil: string | null }
export function pinFailureText(failure: PinFailure): string {
  if (failure.lockedUntil) return `${failure.message} 鎖定至 ${failure.lockedUntil}，請聯絡店長。`;
  return failure.remainingAttempts === null ? failure.message : `${failure.message} 剩餘 ${failure.remainingAttempts} 次。`;
}
