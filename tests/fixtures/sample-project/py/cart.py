"""Modul cart."""

from dataclasses import dataclass, field


@dataclass
class Cart:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{self.id}: {self.name}"


def group_by_tag(items: list[Cart]) -> dict[str, list[Cart]]:
    groups: dict[str, list[Cart]] = {}
    for item in items:
        for tag in item.tags:
            groups.setdefault(tag, []).append(item)
    return groups
