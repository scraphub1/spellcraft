mod config;
mod configuration;
mod registries;
mod connection;
mod armor;
mod command;
mod item_names;
mod items;
mod recipes;
mod block_states;
mod break_data;
mod breaking;
mod blocks;
mod placement;
mod chunk;
mod play;
mod roster;
mod slot;
mod collision_shapes;
mod stats;
mod windows;

use config::Config;
use std::io;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> io::Result<()> {
    let cfg = Arc::new(Config::load());
    spellbook::set_compression_threshold(cfg.compression_threshold);
    let debug = std::env::args().any(|a| a == "--debugutils");
    let mut roster = roster::Roster::new(&cfg.ops);
    roster.set_debug_utils(debug);
    if debug {
        incantation::log_line!("[spellcraft] debug utilities enabled (--debugutils)");
    }
    let roster = Arc::new(roster);
    if debug {
        let ticks = roster.clone();
        std::thread::Builder::new()
            .name("ticks".into())
            .spawn(move || tick_loop(ticks))
            .expect("start tick thread");
    }
    tokio::spawn(console(roster.clone()));
    incantation::log_line!("[spellbook] joinable protocols: {}", spellbook::joinable_summary());
    let listener = TcpListener::bind(&cfg.bind).await?;
    incantation::log_line!("spellcraft listening on {}. Offline mode", cfg.bind);

    loop {
        let (stream, _) = match listener.accept().await {
            Ok(pair) => pair,
            Err(e) => {
                incantation::log_error!("accept failed: {e}");
                continue;
            }
        };
        let cfg = cfg.clone();
        let roster = roster.clone();
        tokio::spawn(async move {
            match connection::handle(stream, cfg, roster).await {
                Ok(()) => {}
                // Clients that close early (status probes, scanners) are normal.
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {}
                Err(e) => incantation::log_error!("connection error: {e}"),
            }
        });
    }
}

/// Reads commands typed into the server's console. The console runs at the
/// top operator level, and its replies go to standard output.
async fn console(roster: Arc<roster::Roster>) {
    use tokio::io::{AsyncBufReadExt, BufReader};
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let line = line.trim().trim_start_matches('/');
        if line.is_empty() {
            continue;
        }
        for reply in command::run(&roster, command::CONSOLE, command::CONSOLE_LEVEL, line) {
            incantation::log_line!("{reply}");
        }
    }
}

/// Runs ticks at the goal rate on its own OS thread, and reports the measured
/// rate each second.
///
/// The loop uses `std::thread::sleep`, not Tokio's timer, because Tokio's timer
/// wakes on whole milliseconds and cannot run ticks faster than 1000 a second.
/// The thread's sleep is accurate to tens of microseconds on Linux.
///
/// Normally ticks are scheduled on a grid of due times, one period apart, so
/// the average rate matches the goal. In fixed mode, the tick due at a given moment is worked out from
/// when the goal was set: a tick that is early waits, and a tick that is late
/// runs at once, so the server catches up. An unlimited goal never waits. A goal
/// of 0 pauses ticks. Changing the goal or the mode starts a new schedule.
///
/// The measured rate is ticks divided by the real time they took. Each tick
/// also advances the debug give tool, if it is running.
fn tick_loop(roster: Arc<roster::Roster>) {
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    tight_timers();

    let mut window_start = Instant::now();
    let mut next_report = window_start + Duration::from_secs(1);
    let mut ticks_in_window: u64 = 0;
    let mut total: u64 = 0;
    let (mut goal, mut fixed) = roster.tick_settings();
    let mut anchor = (Instant::now(), 0u64);
    let mut next_due = Instant::now();

    loop {
        let (g, f) = roster.tick_settings();
        if g != goal || f != fixed {
            goal = g;
            fixed = f;
            anchor = (Instant::now(), total);
            next_due = Instant::now();
        }
        if goal == 0.0 {
            // Paused: no ticks, but the report still goes out, as zero.
            sleep(Duration::from_millis(50));
            let now = Instant::now();
            if now >= next_report {
                roster.publish_tps(0.0);
                window_start = now;
                ticks_in_window = 0;
                next_report = now + Duration::from_secs(1);
            }
            next_due = now;
            continue;
        }
        if goal.is_infinite() {
            std::thread::yield_now();
        } else {
            let period = Duration::from_secs_f64(1.0 / goal);
            if fixed {
                // Each tick has a fixed due time; a late tick catches up at once.
                let due = anchor.0 + period.mul_f64((total - anchor.1) as f64);
                let now = Instant::now();
                if now < due {
                    sleep(due - now);
                }
            } else {
                // Ticks stay on a grid of due times, so a late wake doesn't push later ticks back.
                let now = Instant::now();
                if now < next_due {
                    sleep(next_due - now);
                }
                next_due += period;
                // More than a whole tick behind: restart the grid from now, not in a burst.
                if Instant::now() > next_due + period {
                    next_due = Instant::now();
                }
            }
        }
        let now = Instant::now();

        total += 1;
        ticks_in_window += 1;
        roster.give_step(now);
        roster.crack_step();
        if now >= next_report {
            let elapsed = now.duration_since(window_start).as_secs_f64();
            roster.publish_tps(ticks_in_window as f64 / elapsed);
            roster.publish_stats();
            window_start = now;
            ticks_in_window = 0;
            next_report = now + Duration::from_secs(1);
        }
    }
}

/// Linux lets each thread set how late its sleeps may wake (its timer slack,
/// 50 microseconds by default). Setting it to 1 nanosecond lets a short sleep
/// wake close to the time asked for.
#[cfg(target_os = "linux")]
fn tight_timers() {
    const PR_SET_TIMERSLACK: i32 = 29;
    extern "C" {
        fn prctl(option: i32, ...) -> i32;
    }
    // SAFETY: prctl with PR_SET_TIMERSLACK only changes this thread's timer slack.
    unsafe {
        prctl(PR_SET_TIMERSLACK, 1u64);
    }
}

#[cfg(not(target_os = "linux"))]
fn tight_timers() {}

