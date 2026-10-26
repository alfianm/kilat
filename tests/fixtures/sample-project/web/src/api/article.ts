import { z } from "zod";

export interface Article {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchArticle(id: number): Promise<Article | null> {
  const res = await fetch(`/api/article/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortArticle = <T extends Article>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
