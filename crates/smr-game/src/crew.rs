//! Threads that stay as long as the program does, for work that comes many times a second. What
//! starts new ones each time may lose memory for good: some graphics drivers keep about 50 KB for
//! every thread that ever ran, which made 8 MB a second while track was planned.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, LazyLock, Mutex, mpsc};

type Job = Box<dyn FnOnce() + Send>;

/// How many they are, one for each core but that of whoever asks, and where their work goes.
static CREW: LazyLock<(usize, mpsc::Sender<Job>)> = LazyLock::new(|| {
    let (tell, jobs) = mpsc::channel::<Job>();
    let jobs = Arc::new(Mutex::new(jobs));
    let hire = |_: &usize| {
        let jobs = jobs.clone();
        let work = move || {
            loop {
                let job = jobs.lock().expect("no job is done under the lock").recv();
                let Ok(job) = job else { return };
                job();
            }
        };
        std::thread::Builder::new().name("crew".into()).spawn(work).is_ok()
    };
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    ((1..cores).filter(hire).count(), tell)
});

/// An error once `stop` is set: long work asks between its steps whether it is still wanted.
pub fn go_on(stop: &AtomicBool) -> anyhow::Result<()> {
    anyhow::ensure!(!stop.load(Relaxed), "no longer wanted");
    Ok(())
}

/// `one` of each of `all`, in their order, worked out on all cores. `one` must not ask the crew for
/// anything itself.
pub fn map<T: Sync, R: Send>(all: &[T], one: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let (next, done) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(all.len())));
    let work = || {
        loop {
            let k = next.fetch_add(1, Relaxed);
            let Some(what) = all.get(k) else { return };
            let made = one(what);
            done.lock().expect("nothing is made under the lock").push((k, made));
        }
    };
    let work: &(dyn Fn() + Sync) = &work;
    // SAFETY: only the jobs below have it, and each drops its `tell` after its last use of it. This
    // function does not end, not by a panic either, before all of those are gone.
    let theirs: &'static (dyn Fn() + Sync) = unsafe { std::mem::transmute(work) };
    let (tell, told) = mpsc::channel();
    for _ in 0..CREW.0.min(all.len().saturating_sub(1)) {
        let tell = tell.clone();
        let job = move || drop(tell.send(catch_unwind(AssertUnwindSafe(theirs))));
        CREW.1.send(Box::new(job)).expect("the crew never leaves");
    }
    drop(tell);
    let mine = catch_unwind(AssertUnwindSafe(work));
    let theirs: Vec<_> = told.iter().collect();
    if let Some(failed) = theirs.into_iter().chain([mine]).find_map(Result::err) {
        resume_unwind(failed);
    }
    let mut done = done.into_inner().expect("nothing is made under the lock");
    done.sort_unstable_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::thread;

    #[test]
    fn everything_is_made_in_its_order() {
        for many in [0, 1, 2, 7, 100, 1000] {
            let all: Vec<usize> = (0..many).collect();
            assert_eq!(map(&all, |k| k * k), all.iter().map(|k| k * k).collect::<Vec<_>>());
        }
    }

    /// Work that comes again and again goes to the same threads.
    #[test]
    fn no_new_threads_start() {
        let all = [(); 100];
        let seen: HashSet<_> = (0..200).flat_map(|_| map(&all, |()| thread::current().id())).collect();
        let cores = thread::available_parallelism().map_or(1, |n| n.get());
        assert!(seen.len() <= cores, "{} threads on {cores} cores", seen.len());
    }

    #[test]
    fn a_failure_reaches_whoever_asked_and_the_crew_goes_on() {
        let all: Vec<usize> = (0..50).collect();
        for bad in [0, 20, 49] {
            let tried = catch_unwind(|| map(&all, |&k| if k == bad { resume_unwind(Box::new("bad")) } else { k }));
            assert_eq!(tried.unwrap_err().downcast_ref::<&str>(), Some(&"bad"));
        }
        assert_eq!(map(&all, |&k| k), all);
    }
}
