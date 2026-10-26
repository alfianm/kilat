"""Modul article."""

from dataclasses import dataclass, field


@dataclass
class Article:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{self.id}: {self.name}"


def group_by_tag(items: list[Article]) -> dict[str, list[Article]]:
    groups: dict[str, list[Article]] = {}
    for item in items:
        for tag in item.tags:
            groups.setdefault(tag, []).append(item)
    return groups
