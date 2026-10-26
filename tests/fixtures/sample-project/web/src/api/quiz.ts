import { z } from "zod";

export interface Quiz {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchQuiz(id: number): Promise<Quiz | null> {
  const res = await fetch(`/api/quiz/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortQuiz = <T extends Quiz>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
