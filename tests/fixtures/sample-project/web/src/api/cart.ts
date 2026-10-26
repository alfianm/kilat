import { z } from "zod";

export interface Cart {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchCart(id: number): Promise<Cart | null> {
  const res = await fetch(`/api/cart/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortCart = <T extends Cart>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
