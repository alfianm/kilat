import { z } from "zod";

export interface Lesson {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchLesson(id: number): Promise<Lesson | null> {
  const res = await fetch(`/api/lesson/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortLesson = <T extends Lesson>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
