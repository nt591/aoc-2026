use std::collections::HashMap;

fn preprocess() -> Vec<Vec<usize>> {
    let txt = include_str!("./inputs/day1.txt");
    let input = txt
        .trim()
        .split("\n")
        .map(|s| s.parse::<usize>().expect("Invalid input"))
        .collect::<Vec<usize>>();
    let mut mapping = HashMap::new();
    let mut max_count = 0;
    for input in input {
        let count = mapping.entry(input).and_modify(|e| *e += 1).or_insert(1);
        max_count = max_count.max(*count);
    }
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); max_count + 1];
    for (id, count) in mapping {
        buckets[count].push(id)
    }
    buckets
}
pub fn step1() -> usize {
    let buckets = preprocess();
    let mut ids: Vec<usize> = Vec::new();
    let mut idx = buckets.len() - 1;
    while idx > 0 {
        // idx == count of ids in input, cant have zero count
        if ids.len() >= 3 {
            break;
        }
        let bucket = &buckets[idx];
        ids.extend(bucket);
        idx -= 1;
    }
    ids.iter().fold(1, |a, b| a * b)
}

pub fn step2() -> usize {
    // same as part 1, but three least common items
    let buckets = preprocess();
    let mut ids: Vec<usize> = Vec::new();
    let mut idx = 0;
    while idx < buckets.len() {
        // idx == count of ids in input, cant have zero count
        if ids.len() >= 3 {
            break;
        }
        let bucket = &buckets[idx];
        ids.extend(bucket);
        idx += 1;
    }
    ids.iter().fold(1, |a, b| a * b)
}
