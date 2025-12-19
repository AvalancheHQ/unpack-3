use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::collections::HashMap;

fn hash_map_insert_benchmark(c: &mut Criterion) {
    c.bench_function("hash_map_insert_1000", |b| {
        b.iter(|| {
            let mut map = HashMap::new();
            for i in 0..1000 {
                map.insert(black_box(i), black_box(i * 2));
            }
            map
        })
    });
}

fn string_operations_benchmark(c: &mut Criterion) {
    c.bench_function("string_concat_100", |b| {
        b.iter(|| {
            let mut result = String::new();
            for i in 0..100 {
                result.push_str(&format!("item_{}", black_box(i)));
            }
            result
        })
    });
}

fn vec_operations_benchmark(c: &mut Criterion) {
    c.bench_function("vec_push_10000", |b| {
        b.iter(|| {
            let mut vec = Vec::new();
            for i in 0..10000 {
                vec.push(black_box(i));
            }
            vec
        })
    });
}

criterion_group!(
    benches,
    hash_map_insert_benchmark,
    string_operations_benchmark,
    vec_operations_benchmark
);
criterion_main!(benches);
