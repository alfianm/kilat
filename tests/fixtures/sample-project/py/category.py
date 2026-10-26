"""Modul category."""

from dataclasses import dataclass, field


@dataclass
class Category:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{self.id}: {self.name}"


def group_by_tag(items: list[Category]) -> dict[str, list[Category]]:
    groups: dict[str, list[Category]] = {}
    for item in items:
        for tag in item.tags:
            groups.setdefault(tag, []).append(item)
    return groups
