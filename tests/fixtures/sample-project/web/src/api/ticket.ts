import { z } from "zod";

export interface Ticket {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchTicket(id: number): Promise<Ticket | null> {
  const res = await fetch(`/api/ticket/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortTicket = <T extends Ticket>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
