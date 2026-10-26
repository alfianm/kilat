import { z } from "zod";

export interface Sprint {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchSprint(id: number): Promise<Sprint | null> {
  const res = await fetch(`/api/sprint/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortSprint = <T extends Sprint>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
