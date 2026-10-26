import { z } from "zod";

export interface Order {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchOrder(id: number): Promise<Order | null> {
  const res = await fetch(`/api/order/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortOrder = <T extends Order>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
