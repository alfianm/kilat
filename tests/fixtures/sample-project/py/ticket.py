"""Modul ticket."""

from dataclasses import dataclass, field


@dataclass
class Ticket:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{self.id}: {self.name}"


def group_by_tag(items: list[Ticket]) -> dict[str, list[Ticket]]:
    groups: dict[str, list[Ticket]] = {}
    for item in items:
        for tag in item.tags:
            groups.setdefault(tag, []).append(item)
    return groups
