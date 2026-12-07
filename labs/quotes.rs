const DISTANCE_FEES: [(i32, u16); 3] = [(9, 4), (49, 7), (100, 11)];
const SIZE_FEES: [u16; 3] = [0, 2, 5];

fn quote(distance: i32, size: i32, weekend: bool) -> Option<u16> {
    if !(0..=100).contains(&distance) { return None; }
    let extra = SIZE_FEES.get(usize::try_from(size).ok()?)?;
    let base = DISTANCE_FEES.iter().find(|&&(limit, _)| distance <= limit)?.1;
    Some(base + extra + if weekend { 3 } else { 0 })
}

fn reference(distance: i32, size: i32, weekend: bool) -> Option<u16> {
    let row = match distance {
        0..=9 => [4, 6, 9],
        10..=49 => [7, 9, 12],
        50..=100 => [11, 13, 16],
        _ => return None,
    };
    let index = match size { 0..=2 => size as usize, _ => return None };
    Some(row[index] + u16::from(weekend) * 3)
}

fn mutant(distance: i32, size: i32, weekend: bool) -> Option<u16> {
    quote(if distance == 9 { 10 } else { distance }, size, weekend)
}

fn main() {
    let (mut n, mut killed) = (0, 0);
    for distance in -1..=101 {
        for size in -1..=3 {
            for weekend in [false, true] {
                let want = reference(distance, size, weekend);
                assert_eq!(quote(distance, size, weekend), want, "{distance} {size} {weekend}");
                killed += usize::from(mutant(distance, size, weekend) != want);
                n += 1;
            }
        }
    }
    assert_eq!((n, killed), (1030, 6));
    println!("input combinations: {n}");
    println!("boundary mutation mismatches: {killed}");
    let values: Vec<_> = [9, 10, 49, 50].iter().map(|&x| quote(x, 0, false).unwrap().to_string()).collect();
    println!("size 0, weekday: {}", values.join(" "));
}
