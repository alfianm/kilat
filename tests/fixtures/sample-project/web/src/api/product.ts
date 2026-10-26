import { z } from "zod";

export interface Product {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchProduct(id: number): Promise<Product | null> {
  const res = await fetch(`/api/product/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortProduct = <T extends Product>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
