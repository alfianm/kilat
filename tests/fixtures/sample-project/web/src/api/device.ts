import { z } from "zod";

export interface Device {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchDevice(id: number): Promise<Device | null> {
  const res = await fetch(`/api/device/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortDevice = <T extends Device>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
