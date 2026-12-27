//! Same pool, same tasks, timed with and without work stealing.
//!
//! All the slow tasks sit at the front, so a fixed split gives them all to one
//! thread. Finishing faster than that split means the work was rebalanced, and
//! `FnContext::migrated()` confirms how: it is true when a forked job ran on a
//! different thread than the one that queued it, i.e. it was stolen.

use rayon::{ThreadPool, ThreadPoolBuilder};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

const THREADS: usize = 4;
// Task durations in ms: 4 slow, then 12 fast. Total = 184 ms.
const TASKS: [u64; 16] = [40, 40, 40, 40, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2];

/// Which pool thread ran each task.
type Owners = [AtomicUsize; TASKS.len()];

fn run_task(i: usize, owners: &Owners) {
    owners[i].store(rayon::current_thread_index().unwrap(), Ordering::Relaxed);
    // Spin rather than sleep, so the thread is really busy.
    let end = Instant::now() + Duration::from_millis(TASKS[i]);
    while Instant::now() < end {
        std::hint::spin_loop();
    }
}

/// No stealing: `broadcast` runs the closure once on every thread of the pool,
/// and each thread handles only its own chunk.
fn fixed_split(pool: &ThreadPool, owners: &Owners) {
    let chunk = TASKS.len().div_ceil(pool.current_num_threads());
    pool.broadcast(|ctx| {
        let start = ctx.index() * chunk;
        for i in start..(start + chunk).min(TASKS.len()) {
            run_task(i, owners);
        }
    });
}

/// Stealing: split the range in half until single tasks remain. `join` runs the
/// left half here and queues the right half, which idle threads may steal.
/// (`par_iter` is built on this same mechanism.)
fn fork_join(lo: usize, hi: usize, owners: &Owners, steals: &AtomicUsize) {
    if hi - lo == 1 {
        return run_task(lo, owners);
    }
    let mid = lo + (hi - lo) / 2;
    rayon::join_context(
        |_| fork_join(lo, mid, owners, steals),
        |ctx| {
            if ctx.migrated() {
                steals.fetch_add(1, Ordering::Relaxed);
            }
            fork_join(mid, hi, owners, steals)
        },
    );
}

/// Times `run`, then prints which tasks each thread ran.
fn report(name: &str, threads: usize, run: impl FnOnce(&Owners)) -> Duration {
    let owners: Owners = Default::default();
    let start = Instant::now();
    run(&owners);
    let elapsed = start.elapsed();

    println!("{name}: {:.1} ms", elapsed.as_secs_f64() * 1000.0);
    for t in 0..threads {
        let mine: Vec<usize> = (0..TASKS.len())
            .filter(|&i| owners[i].load(Ordering::Relaxed) == t)
            .collect();
        let busy: u64 = mine.iter().map(|&i| TASKS[i]).sum();
        println!("  thread {t}: {busy:>3} ms of work, tasks {mine:?}");
    }
    elapsed
}

fn main() {
    let pool = ThreadPoolBuilder::new().num_threads(THREADS).build().unwrap();
    let single = ThreadPoolBuilder::new().num_threads(1).build().unwrap();
    let last = TASKS.len();

    // Control: with one thread there is nobody to steal, so expect 0 steals.
    let steals = AtomicUsize::new(0);
    report("fork-join, 1 thread", 1, |owners| {
        single.install(|| fork_join(0, last, owners, &steals))
    });
    println!("  steals: {}\n", steals.load(Ordering::Relaxed));
    assert_eq!(steals.load(Ordering::Relaxed), 0);

    let fixed = report("fixed split, 4 threads", THREADS, |owners| {
        fixed_split(&pool, owners)
    });
    println!("  steals: none possible\n");

    let steals = AtomicUsize::new(0);
    let stealing = report("fork-join, 4 threads", THREADS, |owners| {
        pool.install(|| fork_join(0, last, owners, &steals))
    });
    println!("  steals: {}\n", steals.load(Ordering::Relaxed));
    assert!(steals.load(Ordering::Relaxed) > 0);

    println!(
        "work stealing was {:.1}x faster than the fixed split",
        fixed.as_secs_f64() / stealing.as_secs_f64()
    );
}
