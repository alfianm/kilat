import { z } from "zod";

export interface Address {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchAddress(id: number): Promise<Address | null> {
  const res = await fetch(`/api/address/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortAddress = <T extends Address>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
