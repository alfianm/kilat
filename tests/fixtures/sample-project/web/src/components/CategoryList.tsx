import { useState } from "react";

type Props = { title: string; items: string[] };

export default function CategoryList({ title, items }: Props) {
  const [query, setQuery] = useState("");
  const visible = items.filter((item) => item.includes(query));
  return (
    <section className="list">
      <h2>{title}</h2>
      <input value={query} onChange={(e) => setQuery(e.target.value)} />
      <ul>
        {visible.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    </section>
  );
}
