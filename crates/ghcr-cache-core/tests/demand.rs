use ghcr_cache_core::Demand;

struct Day;

impl Day {
    fn number(day: u64) -> u64 {
        day * 86_400
    }
}

fn hash(letter: &str) -> String {
    letter.repeat(32)
}

/// Counts `hits` downloads of `size` bytes each.
fn ask(demand: &mut Demand, letter: &str, size: u64, hits: u64) {
    for _hit in 0..hits {
        demand.add(&hash(letter), size, 0);
    }
}

#[test]
fn small_nars_asked_for_again_come_first() {
    let mut demand = Demand::new(100, 0);
    ask(&mut demand, "a", 500, 9);
    ask(&mut demand, "b", 10, 2);
    ask(&mut demand, "c", 1, 1);
    ask(&mut demand, "d", 20, 5);
    let all = demand.likeliest(1_000_000, 1_000, 0);
    assert_eq!(all, [hash("b"), hash("d"), hash("a")]);
    assert_eq!(demand.likeliest(120, 1_000, 0), [hash("b"), hash("d")]);
    assert_eq!(demand.likeliest(1_000_000, 100, 0).len(), 2);
}

#[test]
fn what_nobody_asks_for_any_more_fades() {
    let mut demand = Demand::new(100, 0);
    ask(&mut demand, "a", 5, 8);
    assert_eq!(demand.likeliest(99, 99, Day::number(2)).len(), 1);
    assert_eq!(demand.likeliest(99, 99, Day::number(3)).len(), 0);
    demand.add(&hash("a"), 5, Day::number(4));
    demand.add(&hash("a"), 5, Day::number(9_000));
    assert_eq!(demand.likeliest(99, 99, Day::number(9_000)).len(), 0);
}

#[test]
fn a_full_memory_forgets_the_rarest() {
    let mut demand = Demand::new(2, 0);
    ask(&mut demand, "a", 5, 8);
    ask(&mut demand, "b", 5, 1);
    ask(&mut demand, "c", 5, 2);
    assert_eq!(demand.likeliest(99, 99, 0), [hash("a"), hash("c")]);
}

#[test]
fn the_counts_survive_a_restart() {
    let mut demand = Demand::new(100, 0);
    ask(&mut demand, "a", 5, 8);
    ask(&mut demand, "b", 6, 3);
    let saved = demand.to_save(1);
    let mut next = Demand::new(100, Day::number(1));
    next.add(&hash("a"), 5, Day::number(1));
    next.restore(&saved, Day::number(1));
    let expected = format!("1 {} 5 5", hash("a"));
    assert_eq!(next.to_save(9), expected);
    for other in ["", "x", "1 a b c", "1 a"] {
        next.restore(other, Day::number(1));
    }
    assert_eq!(next.to_save(9), expected);
}
