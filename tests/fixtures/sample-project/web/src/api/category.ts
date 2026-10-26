import { z } from "zod";

export interface Category {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchCategory(id: number): Promise<Category | null> {
  const res = await fetch(`/api/category/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortCategory = <T extends Category>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
