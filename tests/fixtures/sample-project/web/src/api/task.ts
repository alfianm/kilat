import { z } from "zod";

export interface Task {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchTask(id: number): Promise<Task | null> {
  const res = await fetch(`/api/task/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortTask = <T extends Task>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
