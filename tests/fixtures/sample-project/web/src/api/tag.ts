import { z } from "zod";

export interface Tag {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchTag(id: number): Promise<Tag | null> {
  const res = await fetch(`/api/tag/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortTag = <T extends Tag>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
