// The same scoring as bench.mjs: strings with std's hasher, strings with a fast hasher, numbers.
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;
use std::hint::black_box;
use std::time::Instant;

fn strings<S: BuildHasher>(others: &[Vec<String>], mine: &HashSet<String, S>, weight: &HashMap<String, f64, S>) -> f64 {
    let mut sum = 0.0;
    for p in others {
        for t in p {
            if mine.contains(t) {
                sum += weight[t];
            }
        }
    }
    sum
}

fn numbers(others: &[Vec<u32>], value: &[f64]) -> f64 {
    let mut sum = 0.0;
    for p in others {
        for &t in p {
            sum += value[t as usize];
        }
    }
    sum
}

fn whole(others: &[Vec<u32>], value: &[i32]) -> f64 {
    let mut sum = 0;
    for p in others {
        for &t in p {
            sum += value[t as usize];
        }
    }
    sum as f64
}

fn measure(name: &str, mut f: impl FnMut() -> f64) {
    let mut sum = 0.0;
    for _ in 0..500 {
        sum = f();
    }
    let mut us = Vec::new();
    for _ in 0..11 {
        let t = Instant::now();
        for _ in 0..300 {
            sum = f();
        }
        us.push(t.elapsed().as_secs_f64() * 1e6 / 300.0);
    }
    us.sort_by(f64::total_cmp);
    println!("rust\t{name}\t{:.1}\t{:.1}\t{:.1}\t{sum}", us[5], us[0], us[10]);
}

fn main() {
    let text = std::fs::read_to_string(std::env::args().nth(1).expect("data.txt")).unwrap();
    let people: Vec<Vec<String>> = text.trim().lines().map(|l| l.split('|').map(String::from).collect()).collect();
    let mut order: Vec<&String> = Vec::new();
    let mut count: HashMap<&String, u32> = HashMap::new();
    for t in people.iter().flatten() {
        let n = count.entry(t).or_insert(0);
        if *n == 0 {
            order.push(t);
        }
        *n += 1;
    }
    let weight: HashMap<String, f64> = count.iter().map(|(t, n)| (t.to_string(), (100000 / n) as f64)).collect();
    let (me, others) = people.split_first().unwrap();

    let mine: HashSet<String> = me.iter().cloned().collect();
    measure("strings, std hasher", || strings(black_box(others), &mine, &weight));
    let mine2: HashSet<String, ahash::RandomState> = me.iter().cloned().collect();
    let weight2: HashMap<String, f64, ahash::RandomState> = weight.iter().map(|(k, v)| (k.clone(), *v)).collect();
    measure("strings, ahash", || strings(black_box(others), &mine2, &weight2));

    let id: HashMap<&String, u32> = order.iter().enumerate().map(|(i, t)| (*t, i as u32)).collect();
    let nums: Vec<Vec<u32>> = others.iter().map(|p| p.iter().map(|t| id[t]).collect()).collect();
    let mut value = vec![0.0; order.len()];
    for t in me {
        value[id[t] as usize] = weight[t];
    }
    measure("numbers, float weights", || numbers(black_box(&nums), black_box(&value)));
    let ints: Vec<i32> = value.iter().map(|v| *v as i32).collect();
    measure("numbers, whole weights", || whole(black_box(&nums), black_box(&ints)));
}
