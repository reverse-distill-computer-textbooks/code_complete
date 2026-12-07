"""Fictitious delivery-point example for table design and boundary tests."""
from itertools import product

DISTANCE_FEES = ((9, 4), (49, 7), (100, 11))
SIZE_FEES = (0, 2, 5)

def quote(distance, size, weekend):
    if not (0 <= distance <= 100 and 0 <= size < len(SIZE_FEES)):
        return None
    base = next(points for limit, points in DISTANCE_FEES if distance <= limit)
    return base + SIZE_FEES[size] + (3 if weekend else 0)

def reference(distance, size, weekend):
    # Business table split independently into one explicit row per region.
    matrix = next((fees for distances, fees in (
        (range(0, 10), (4, 6, 9)),
        (range(10, 50), (7, 9, 12)),
        (range(50, 101), (11, 13, 16)),
    ) if distance in distances), None)
    if matrix is None or size not in (0, 1, 2):
        return None
    return matrix[size] + 3 * weekend

def mutant(distance, size, weekend):
    # Deliberately wrong boundary; use only as a checks-of-tests teaching case.
    return quote(distance + 1 if distance == 9 else distance, size, weekend)

def main():
    n = killed = 0
    for case in product(range(-1, 102), range(-1, 4), (False, True)):
        want = reference(*case)
        assert quote(*case) == want, case
        killed += mutant(*case) != want
        n += 1
    assert (n, killed) == (1030, 6)
    print("input combinations:", n)
    print("boundary mutation mismatches:", killed)
    print("size 0, weekday:", *(quote(n, 0, False) for n in (9, 10, 49, 50)))

if __name__ == "__main__":
    main()
