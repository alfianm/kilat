"""Modul comment."""

from dataclasses import dataclass, field


@dataclass
class Comment:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{self.id}: {self.name}"


def group_by_tag(items: list[Comment]) -> dict[str, list[Comment]]:
    groups: dict[str, list[Comment]] = {}
    for item in items:
        for tag in item.tags:
            groups.setdefault(tag, []).append(item)
    return groups
