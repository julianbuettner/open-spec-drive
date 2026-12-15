export class Queue<T> {
  private items: T[] = [];

  push(item: T): void {
    this.items.push(item);
  }

  pop(): T | undefined {
    return this.items.shift();
  }

  get size(): number {
    return this.items.length;
  }
}

export async function drain<T>(queue: Queue<T>): Promise<T[]> {
  const drained: T[] = [];
  for (let item = queue.pop(); item !== undefined; item = queue.pop()) {
    drained.push(await Promise.resolve(item));
  }
  return drained;
}
