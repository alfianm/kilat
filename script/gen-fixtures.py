#!/usr/bin/env python3
"""Generate tests/fixtures/sample-project: ~200 file campuran + 1 file Rust 10.000 baris.

Deterministik (tanpa random) supaya hasil identik di setiap mesin.
Pemakaian: python3 script/gen-fixtures.py
"""

import os
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent / "tests" / "fixtures" / "sample-project"

PHP = """<?php

namespace App\\Http\\Controllers;

use App\\Models\\{model};
use Illuminate\\Http\\Request;

class {name}Controller extends Controller
{{
    /** Tampilkan daftar {model}. */
    public function index(Request $request)
    {{
        $items = {model}::query()
            ->where('active', true)
            ->orderBy('created_at', 'desc')
            ->paginate(20);

        return view('{slug}.index', ['items' => $items]);
    }}

    public function store(Request $request)
    {{
        $data = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['nullable', 'email'],
        ]);
        ${slug} = {model}::create($data);

        return redirect()->route('{slug}.show', ${slug})->with('status', "Tersimpan #{{${slug}->id}}");
    }}
}}
"""

BLADE = """@extends('layouts.app')

@section('content')
<div class="container mx-auto">
    <h1 class="text-2xl">{{{{ __('{title}') }}}}</h1>
    @foreach ($items as $item)
        <x-card :item="$item" wire:key="item-{{{{ $item->id }}}}">
            {{{{ $item->name }}}}
        </x-card>
    @endforeach
    {{{{ $items->links() }}}}
</div>
<script>
    document.querySelectorAll('[data-confirm]').forEach((el) => {{
        el.addEventListener('click', (e) => {{ if (!confirm(el.dataset.confirm)) e.preventDefault(); }});
    }});
</script>
@endsection
"""

TS = """import {{ z }} from "zod";

export interface {name} {{
  id: number;
  name: string;
  tags: string[];
  createdAt: Date;
}}

const schema = z.object({{ id: z.number(), name: z.string().min(1) }});

export async function fetch{name}(id: number): Promise<{name} | null> {{
  const res = await fetch(`/api/{slug}/${{id}}`);
  if (!res.ok) return null;
  const json = (await res.json()) as unknown;
  const parsed = schema.parse(json);
  return {{ ...parsed, tags: [], createdAt: new Date() }};
}}

export const sort{name} = <T extends {name}>(items: T[]): T[] =>
  [...items].sort((a, b) => a.name.localeCompare(b.name));
"""

TSX = """import {{ useState }} from "react";

type Props = {{ title: string; items: string[] }};

export default function {name}List({{ title, items }}: Props) {{
  const [query, setQuery] = useState("");
  const visible = items.filter((item) => item.includes(query));
  return (
    <section className="list">
      <h2>{{title}}</h2>
      <input value={{query}} onChange={{(e) => setQuery(e.target.value)}} />
      <ul>
        {{visible.map((item) => (
          <li key={{item}}>{{item}}</li>
        ))}}
      </ul>
    </section>
  );
}}
"""

VUE = """<template>
  <div class="{slug}">
    <h2>{{{{ title }}}}</h2>
    <button @click="count++" :disabled="count > 10">Klik {{{{ count }}}}</button>
    <ul v-if="items.length">
      <li v-for="item in items" :key="item.id">{{{{ item.name }}}}</li>
    </ul>
  </div>
</template>

<script setup lang="ts">
import {{ ref, computed }} from "vue";

const props = defineProps<{{ title: string; items: {{ id: number; name: string }}[] }}>();
const count = ref(0);
const total = computed(() => props.items.length + count.value);
</script>

<style scoped>
.{slug} {{ display: flex; gap: 8px; color: #333; }}
</style>
"""

RUST = """//! Modul {slug}.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct {name} {{
    pub id: u64,
    pub name: String,
    pub tags: Vec<String>,
}}

impl {name} {{
    pub fn new(id: u64, name: impl Into<String>) -> Self {{
        Self {{ id, name: name.into(), tags: Vec::new() }}
    }}

    pub fn index(items: &[{name}]) -> HashMap<u64, &{name}> {{
        items.iter().map(|item| (item.id, item)).collect()
    }}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn builds_index() {{
        let items = vec![{name}::new(1, "a"), {name}::new(2, "b")];
        assert_eq!({name}::index(&items).len(), 2);
    }}
}}
"""

GO = """package {slug}

import (
\t"errors"
\t"fmt"
)

// {name} menyimpan data contoh.
type {name} struct {{
\tID   int
\tName string
}}

var ErrNotFound = errors.New("{slug}: not found")

func Find(items []{name}, id int) (*{name}, error) {{
\tfor i := range items {{
\t\tif items[i].ID == id {{
\t\t\treturn &items[i], nil
\t\t}}
\t}}
\treturn nil, fmt.Errorf("find %d: %w", id, ErrNotFound)
}}
"""

PY = """\"\"\"Modul {slug}.\"\"\"

from dataclasses import dataclass, field


@dataclass
class {name}:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{{self.id}}: {{self.name}}"


def group_by_tag(items: list[{name}]) -> dict[str, list[{name}]]:
    groups: dict[str, list[{name}]] = {{}}
    for item in items:
        for tag in item.tags:
            groups.setdefault(tag, []).append(item)
    return groups
"""

NAMES = [
    "User", "Order", "Invoice", "Product", "Category", "Payment", "Shipment", "Review",
    "Coupon", "Cart", "Address", "Report", "Ticket", "Comment", "Article", "Tag",
    "Session", "Device", "Course", "Student", "Teacher", "Lesson", "Quiz", "Badge",
    "Team", "Project", "Task", "Sprint", "Release", "Asset",
]


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def big_rust_file() -> str:
    """File Rust tepat 10.000 baris untuk benchmark."""
    lines = ["//! File besar untuk benchmark parse + highlight (10.000 baris).", ""]
    i = 0
    while len(lines) + 22 <= 9998:
        lines += [
            f"/// Struct nomor {i}.",
            "#[derive(Debug, Clone, Default)]",
            f"pub struct Item{i} {{",
            "    pub id: u64,",
            "    pub name: String,",
            "    pub values: Vec<(u32, Option<String>)>,",
            "}",
            "",
            f"impl Item{i} {{",
            "    pub fn total(&self) -> u64 {",
            "        let mut sum = 0u64;",
            "        for (value, label) in &self.values {",
            "            if let Some(label) = label.as_deref() {",
            "                sum += label.len() as u64 * u64::from(*value);",
            "            } else {",
            "                sum = sum.wrapping_add(0x1F);",
            "            }",
            "        }",
            '        format!("{}-{}", self.id, self.name).len() as u64 + sum',
            "    }",
            "}",
            "",
        ]
        i += 1
    while len(lines) < 9998:
        lines.append(f"// padding {len(lines)}")
    lines += ["", "pub fn main() {}"]
    assert len(lines) == 10000, len(lines)
    return "\n".join(lines) + "\n"


def main() -> None:
    if ROOT.exists():
        shutil.rmtree(ROOT)
    count = 0
    for idx, name in enumerate(NAMES):
        slug = name.lower()
        model = name
        write(ROOT / "app" / "Http" / "Controllers" / f"{name}Controller.php",
              PHP.format(name=name, model=model, slug=slug))
        write(ROOT / "resources" / "views" / slug / "index.blade.php",
              BLADE.format(title=name + " list"))
        write(ROOT / "web" / "src" / "api" / f"{slug}.ts", TS.format(name=name, slug=slug))
        write(ROOT / "web" / "src" / "components" / f"{name}List.tsx", TSX.format(name=name))
        write(ROOT / "web" / "src" / "views" / f"{name}Panel.vue", VUE.format(slug=slug))
        write(ROOT / "core" / "src" / f"{slug}.rs", RUST.format(name=name, slug=slug))
        write(ROOT / "svc" / slug / f"{slug}.go", GO.format(name=name, slug=slug))
        count += 7
        if idx < 20:
            write(ROOT / "py" / f"{slug}.py", PY.format(name=name, slug=slug))
            count += 1
    write(ROOT / "core" / "src" / "big.rs", big_rust_file())
    write(ROOT / ".gitignore", "node_modules/\nvendor/\n*.log\n")
    write(ROOT / "README.md", "# Sample project\n\nFixture untuk `script/measure.sh`.\n")
    write(ROOT / "composer.json", '{\n  "name": "kilat/sample",\n  "require": {"php": "^8.3"}\n}\n')
    write(ROOT / "Dockerfile", "FROM php:8.3-fpm\nWORKDIR /app\nCOPY . .\nRUN composer install\n")
    count += 5
    print(f"{count} file ditulis ke {ROOT}")


if __name__ == "__main__":
    main()
