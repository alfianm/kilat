"""Modul contoh."""

from dataclasses import dataclass, field


@dataclass
class User:
    id: int
    name: str
    tags: list[str] = field(default_factory=list)

    def label(self) -> str:
        return f"{self.id}: {self.name}"


def group(users: list[User]) -> dict[str, list[User]]:
    result: dict[str, list[User]] = {}
    for user in users:
        for tag in user.tags:
            result.setdefault(tag, []).append(user)
    return result if result else {}


if __name__ == "__main__":
    print(group([User(1, "a", ["x"])]), None, True)
