export const denominations = [1000, 500, 100, 50, 10, 5, 1] as const;
export function countCash(counts: readonly string[]): number | null {
  if (counts.length !== denominations.length) return null;
  let total = 0;
  for (const [index, count] of counts.entries()) {
    if (!/^\d+$/.test(count)) return null;
    const quantity = Number(count);
    if (!Number.isSafeInteger(quantity)) return null;
    total += quantity * denominations[index]!;
    if (!Number.isSafeInteger(total)) return null;
  }
  return total;
}
