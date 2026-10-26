import { useState } from "react";

type Props = { title: string; items: string[] };

export function List({ title, items }: Props) {
  const [query, setQuery] = useState<string>("");
  const visible = items.filter((item) => item.includes(query));
  return (
    <section className="list" data-count={visible.length}>
      <h2>{title}</h2>
      <input value={query} onChange={(e) => setQuery(e.target.value)} />
      {visible.map((item) => <li key={item}>{item}</li>)}
    </section>
  );
}
