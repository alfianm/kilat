import { z } from "zod";

export interface User {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchUser(id: number): Promise<User | null> {
  const res = await fetch(`/api/user/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortUser = <T extends User>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
