"""Modul coupon."""

from dataclasses import dataclass, field


@dataclass
class Coupon:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{self.id}: {self.name}"


def group_by_tag(items: list[Coupon]) -> dict[str, list[Coupon]]:
    groups: dict[str, list[Coupon]] = {}
    for item in items:
        for tag in item.tags:
            groups.setdefault(tag, []).append(item)
    return groups
