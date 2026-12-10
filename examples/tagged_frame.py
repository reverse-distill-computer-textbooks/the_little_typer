"""Tuple model of a variable-size payload with a required marker."""
from collections.abc import Sequence


def add_marker(marker: int, payload: Sequence[int]) -> tuple[int, ...]:
    return (marker, *payload)


def retag(marker: int, frame: Sequence[int]) -> tuple[int, ...] | None:
    return add_marker(marker, frame[1:]) if frame else None


if __name__ == "__main__":
    result = retag(7, (2, 4, 9))
    assert result is not None
    print(*result)
