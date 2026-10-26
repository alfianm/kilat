import { z } from "zod";

export interface Shipment {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchShipment(id: number): Promise<Shipment | null> {
  const res = await fetch(`/api/shipment/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortShipment = <T extends Shipment>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
