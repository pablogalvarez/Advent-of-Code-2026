use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args.len() > 2 {
        println!("Uso `cargo run -- filename`");
        return;
    }

    let v_ids = get_ids_from_input(&args[1]);
    let ids_by_occurrence: HashMap<String, u8> = group_by_occurrences(v_ids);

    let mut result: u32 = 1;

    // let three_most_frequent = get_three_most_frequent(&ids_by_occurrence);
    // for (occ, id) in three_most_frequent.into_iter() {
    //     let id: u32 = id.parse().unwrap();
    //     result *= id;
    // }
    let three_least_frequent = get_three_least_frequent(&ids_by_occurrence);
    for (occ, id) in three_least_frequent.into_iter() {
        let id: u32 = id.parse().unwrap();
        result *= id;
    }
    println!("Resultado final: {result}");
}

fn get_ids_from_input(filename: &str) -> Vec<String> {
    fs::read_to_string(filename)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

fn group_by_occurrences(v_ids: Vec<String>) -> HashMap<String, u8> {
    let mut ids_by_occurrence: HashMap<String, u8> = HashMap::new();
    for id in v_ids {
        *ids_by_occurrence.entry(id).or_default() += 1;
    }
    return ids_by_occurrence;
}

fn get_three_most_frequent(ids_by_ocurrence: &HashMap<String, u8>) -> Vec<(&u8, &String)> {
    let mut heap = BinaryHeap::with_capacity(4);
    for (id, count) in ids_by_ocurrence {
        heap.push(Reverse((count, id)));
        if heap.len() > 3 {
            heap.pop();
        }
    }
    heap.into_sorted_vec().into_iter().map(|h| h.0).collect()
}

fn get_three_least_frequent(ids_by_ocurrence: &HashMap<String, u8>) -> Vec<(&u8, &String)> {
    let mut heap = BinaryHeap::with_capacity(4);
    for (id, count) in ids_by_ocurrence {
        heap.push((count, id));
        if heap.len() > 3 {
            heap.pop();
        }
    }
    heap.into_sorted_vec()
}
