import { z } from "zod";

export interface Team {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchTeam(id: number): Promise<Team | null> {
  const res = await fetch(`/api/team/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortTeam = <T extends Team>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
