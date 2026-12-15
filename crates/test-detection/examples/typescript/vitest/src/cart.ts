export interface Item {
  name: string;
  price: number;
  quantity: number;
}

export function total(items: Item[]): number {
  return items.reduce((sum, item) => sum + item.price * item.quantity, 0);
}

export function discount(amount: number, percent: number): number {
  if (percent < 0 || percent > 100) {
    throw new RangeError(`no discount of ${percent} %`);
  }
  return amount - (amount * percent) / 100;
}

export const identity = <T,>(value: T): T => value;
