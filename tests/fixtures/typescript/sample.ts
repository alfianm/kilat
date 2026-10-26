import { readFile } from "node:fs/promises";

export interface Item<T> {
  id: number;
  value: T;
  tags?: string[];
}

enum Status { Active = "active", Archived = "archived" }

// Ambil item, kembalikan null kalau gagal.
export async function load<T>(path: string, fallback: T): Promise<Item<T> | null> {
  try {
    const raw = await readFile(path, "utf8");
    const parsed = JSON.parse(raw) as Item<T>;
    return parsed.id > 0 ? parsed : null;
  } catch (err: unknown) {
    console.error(`gagal: ${path}`, err);
    return { id: -1, value: fallback };
  }
}

class Store {
  private items = new Map<number, Item<string>>();
  get size(): number { return this.items.size; }
}
