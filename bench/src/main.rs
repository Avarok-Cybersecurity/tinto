//! Runs one benchmark cell and prints one JSON line on stdout.
//! Usage: tinto-bench <contender> <workload> <threads> | list
//! Contenders: tinto, colored, owo-colors. Threads > 1 run the workload on every thread at
//! once; ns/op is wall time divided by the operations each thread performed.

mod count;
mod workloads;

use std::sync::Barrier;
use std::time::Instant;

use workloads::{Runner, WORKLOADS};

#[global_allocator]
static ALLOCATOR: count::Counting = count::Counting;

const SAMPLES: usize = 5;
const CONTENDERS: [(&str, &str); 3] = [
    ("tinto", "0.1.0"),
    ("colored", "3.1.1"),
    ("owo-colors", "4.4.2"),
];
const MULTI_THREADED: (&str, [usize; 2]) = ("build_format", [4, 16]);

/// Times a closure: a warm-up, then `SAMPLES` timed runs of `ops` calls on each of `threads`
/// threads; reports the median ns per call and the allocations per call.
struct Measure {
    threads: usize,
    ops: u64,
}

impl Runner<(f64, f64)> for Measure {
    fn run<F: Fn(&mut String) + Sync>(self, op: F) -> (f64, f64) {
        let allocs = count::allocations_per_op(&op, 1000);
        let once = |op: &F| {
            let barrier = Barrier::new(self.threads + 1);
            std::thread::scope(|s| {
                for _ in 0..self.threads {
                    s.spawn(|| {
                        let mut sink = String::with_capacity(16 * 1024);
                        barrier.wait();
                        for _ in 0..self.ops {
                            sink.clear();
                            op(std::hint::black_box(&mut sink));
                        }
                        std::hint::black_box(&sink);
                    });
                }
                barrier.wait();
                Instant::now()
            })
            .elapsed()
        };
        once(&op);
        let mut samples: Vec<f64> = (0..SAMPLES)
            .map(|_| once(&op).as_nanos() as f64 / self.ops as f64)
            .collect();
        samples.sort_by(f64::total_cmp);
        (samples[SAMPLES / 2], allocs)
    }
}

/// Runs a closure once and returns what it wrote.
struct Capture;

impl Runner<String> for Capture {
    fn run<F: Fn(&mut String) + Sync>(self, op: F) -> String {
        let mut sink = String::new();
        op(&mut sink);
        sink
    }
}

fn dispatch<R>(contender: &str, workload: &str, run: impl Runner<R>) -> Option<R> {
    match contender {
        "tinto" => workloads::tinto(workload, run),
        "colored" => workloads::colored(workload, run),
        "owo-colors" => workloads::owo(workload, run),
        _ => None,
    }
}

fn main() {
    // Colour on for both crates that decide it at run time, and 24-bit colour allowed.
    std::env::set_var("COLORTERM", "truecolor");
    tinto::control::set_override(true);
    colored::control::set_override(true);

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("list") {
        for (contender, _) in CONTENDERS {
            for workload in WORKLOADS {
                println!("{contender} {workload} 1");
            }
            for threads in MULTI_THREADED.1 {
                println!("{contender} {} {threads}", MULTI_THREADED.0);
            }
        }
        return;
    }
    let [contender, workload, threads] = args.as_slice() else {
        fail("usage: tinto-bench <contender> <workload> <threads> | list")
    };
    let threads: usize = threads
        .parse()
        .unwrap_or_else(|_| fail("threads must be an integer"));
    let version = CONTENDERS
        .iter()
        .find(|c| c.0 == contender)
        .map_or_else(|| fail("unknown contender"), |c| c.1);
    if contender != "owo-colors" {
        let ours = dispatch("tinto", workload, Capture).unwrap_or_else(|| fail("unknown workload"));
        let theirs =
            dispatch("colored", workload, Capture).unwrap_or_else(|| fail("unknown workload"));
        if ours != theirs {
            fail(&format!(
                "output differs for {workload}: {ours:?} vs {theirs:?}"
            ));
        }
    }
    let ops = if workload == "long_4k" {
        20_000
    } else {
        200_000
    };
    let (ns_per_op, allocs_per_op) = dispatch(contender, workload, Measure { threads, ops })
        .unwrap_or_else(|| fail(&format!("unknown cell {contender}/{workload}")));
    println!(
        "{{\"contender\":\"{contender}\",\"version\":\"{version}\",\"workload\":\"{workload}\",\"threads\":{threads},\"ops\":{ops},\"nsPerOp\":{ns_per_op:.3},\"allocsPerOp\":{allocs_per_op:.3},\"samples\":{SAMPLES}}}"
    );
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2)
}
