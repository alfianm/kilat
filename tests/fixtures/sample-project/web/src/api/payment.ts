import { z } from "zod";

export interface Payment {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchPayment(id: number): Promise<Payment | null> {
  const res = await fetch(`/api/payment/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortPayment = <T extends Payment>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
