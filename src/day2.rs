use std::collections::HashMap;
#[repr(isize)]
#[derive(Copy, Clone)]
enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}
const CARDINALITY: isize = 6;

impl From<char> for Waypoint {
    fn from(c: char) -> Waypoint {
        match c {
            'r' => Waypoint::R,
            'o' => Waypoint::O,
            'y' => Waypoint::Y,
            'g' => Waypoint::G,
            'b' => Waypoint::B,
            'v' => Waypoint::V,
            c => panic!("Unexpected char {c}"),
        }
    }
}

fn count_distance(s: &str) -> isize {
    let mut distance = 0;
    let mut curr_pos = Waypoint::R; // starting position
    for c in s.chars() {
        let next_pos = Waypoint::from(c);
        let mut next = next_pos as isize;
        let curr = curr_pos as isize;
        // if next is earlier in the sequence, we need to pad
        if next <= curr {
            next += CARDINALITY;
        }
        distance += next - curr;
        curr_pos = next_pos;
    }

    distance
}

pub fn step1() -> isize {
    let s = include_str!("./inputs/day2.txt").trim();
    count_distance(s)
}

pub fn step2() -> isize {
    // interestingly, i think what we want is to basically try and go BACKWARDS from every starting
    // point to find the next element that's furthest. so, for the input string
    // 1) count every instance
    // 2) start with r, bundle them together. Then go backwards to v, take all vs, then back to b,
    //    take all bs, etc
    let mut counter: HashMap<char, usize> = HashMap::new();
    let s = include_str!("./inputs/day2.txt").trim();
    for c in s.chars() {
        counter.entry(c).and_modify(|v| *v += 1).or_insert(1);
    }
    let ordered_walk = "rvbgyo"; // hardcode my backwards walk
    let mut sorted = String::with_capacity(s.len());
    for step in ordered_walk.chars() {
        match counter.get(&step) {
            Some(cnt) => sorted.push_str(&std::iter::repeat(step).take(*cnt).collect::<String>()),
            None => (),
        }
    }

    count_distance(&sorted)
}

mod tests {
    use crate::day2::count_distance;

    #[test]
    fn walks_forward() {
        assert_eq!(count_distance("roygbv"), 11);
        assert_eq!(count_distance("vbgyor"), 30);
        assert_eq!(count_distance("vvvvvv"), 35);
    }
}
