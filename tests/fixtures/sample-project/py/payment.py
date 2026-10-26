"""Modul payment."""

from dataclasses import dataclass, field


@dataclass
class Payment:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{self.id}: {self.name}"


def group_by_tag(items: list[Payment]) -> dict[str, list[Payment]]:
    groups: dict[str, list[Payment]] = {}
    for item in items:
        for tag in item.tags:
            groups.setdefault(tag, []).append(item)
    return groups
