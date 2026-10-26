import { z } from "zod";

export interface Review {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchReview(id: number): Promise<Review | null> {
  const res = await fetch(`/api/review/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortReview = <T extends Review>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
