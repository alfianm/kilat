"""Modul student."""

from dataclasses import dataclass, field


@dataclass
class Student:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{self.id}: {self.name}"


def group_by_tag(items: list[Student]) -> dict[str, list[Student]]:
    groups: dict[str, list[Student]] = {}
    for item in items:
        for tag in item.tags:
            groups.setdefault(tag, []).append(item)
    return groups
