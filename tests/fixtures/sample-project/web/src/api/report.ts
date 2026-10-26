import { z } from "zod";

export interface Report {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchReport(id: number): Promise<Report | null> {
  const res = await fetch(`/api/report/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortReport = <T extends Report>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
