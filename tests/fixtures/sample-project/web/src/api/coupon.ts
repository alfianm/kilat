import { z } from "zod";

export interface Coupon {
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}

const schema = z.object({ id: z.number(), name: z.string().min(1) });

export async function fetchCoupon(id: number): Promise<Coupon | null> {
  const res = await fetch(`/api/coupon/${id}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return { ...parsed, tags: [], createdAt: new Date() };
}

export const sortCoupon = <T extends Coupon>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
