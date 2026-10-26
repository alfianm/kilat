import { readFile } from "node:fs/promises";

// Muat konfigurasi, kembalikan default kalau gagal.
export async function loadConfig(path, fallback = {}) {
  try {
    const raw = await readFile(path, "utf8");
    return { ...fallback, ...JSON.parse(raw) };
  } catch (err) {
    console.warn(`config ${path} gagal: ${err.message}`);
    return fallback;
  }
}

class Counter {
  #count = 0;
  increment(step = 1) { this.#count += step; return this.#count; }
}

const pattern = /^v(\d+)\.(\d+)$/;
export const Button = ({ label }) => <button className="btn">{label}</button>;
