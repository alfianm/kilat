"""Modul user."""

from dataclasses import dataclass, field


@dataclass
class User:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{self.id}: {self.name}"


def group_by_tag(items: list[User]) -> dict[str, list[User]]:
    groups: dict[str, list[User]] = {}
    for item in items:
        for tag in item.tags:
            groups.setdefault(tag, []).append(item)
    return groups
