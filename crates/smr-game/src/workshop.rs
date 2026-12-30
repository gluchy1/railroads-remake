//! Our cars are made off the main thread: painting one takes many times longer than a frame. Their
//! pictures then go to the card one in a frame. Where one cannot be made the game's car stays.
use crate::steel::{Made, Picture, Shape, Size, make};
use std::collections::{HashMap, HashSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, LazyLock, Mutex, mpsc};

type Job = Box<dyn FnOnce() + Send>;

/// Threads that stay (see `crew`, which must not wait for work as long as this): half of the cores, so
/// that the game goes on beside them, two at least. The game goes first where both want a core.
static BENCH: LazyLock<Option<mpsc::Sender<Job>>> = LazyLock::new(|| {
    let (tell, jobs) = mpsc::channel::<Job>();
    let jobs = Arc::new(Mutex::new(jobs));
    let half = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(2, 6);
    let hired = (0..half).filter(|_| {
        let jobs = jobs.clone();
        let work = move || {
            stand_back();
            loop {
                let job = jobs.lock().unwrap_or_else(|e| e.into_inner()).recv();
                let Ok(job) = job else { return };
                job();
            }
        };
        std::thread::Builder::new().name("cars".into()).spawn(work).is_ok()
    });
    (hired.count() > 0).then_some(tell)
});

/// This thread has time.
fn stand_back() {
    #[cfg(target_os = "macos")]
    {
        const UTILITY: u32 = 0x11;
        unsafe extern "C" {
            fn pthread_set_qos_class_self_np(class: u32, relative: i32) -> i32;
        }
        // SAFETY: it only says how urgent the thread that calls it is.
        unsafe { pthread_set_qos_class_self_np(UTILITY, 0) };
    }
    #[cfg(target_os = "linux")]
    {
        unsafe extern "C" {
            fn setpriority(which: u32, who: u32, nice: i32) -> i32;
        }
        // SAFETY: the same; on Linux "this process" (0, 0) is the thread that calls it.
        unsafe { setpriority(0, 0, 10) };
    }
    #[cfg(windows)]
    {
        const BELOW_NORMAL: i32 = -1;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentThread() -> *mut std::ffi::c_void;
            fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
        }
        // SAFETY: the same.
        unsafe { SetThreadPriority(GetCurrentThread(), BELOW_NORMAL) };
    }
}

fn give(job: Job) {
    match &*BENCH {
        // (if all workers are gone it is done here)
        Some(bench) => bench.send(job).unwrap_or_else(|mpsc::SendError(job)| job()),
        None => job(),
    }
}

/// `--pictures DIR`: where to put the pictures of each car that is made, for those who paint them.
static SHOWN: LazyLock<Option<std::path::PathBuf>> = LazyLock::new(|| {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|a| a == "--pictures").and_then(|i| args.get(i + 1)).map(Into::into)
});

fn show(dir: &std::path::Path, made: &Made, took: std::time::Duration) {
    let triangles = |m: &crate::wagon_model::Mesh| m.triangles.len();
    let (car, bytes) = (&made.shape, |p: &Picture| if let Picture::Packed(f) = p { f.len() } else { 0 });
    let all: usize = made.pictures.iter().map(|p| bytes(&p.1)).sum();
    let name = made.pictures.first().map_or("", |p| &p.0);
    eprintln!("{name}: {took:.0?}, {} triangles, {} KB packed", triangles(&car.shell) + triangles(&car.windows), all / 1024);
    for (name, picture) in &made.pictures {
        let (width, height, bytes) = match picture {
            Picture::Plain([w, h], pixels) => (*w, *h, pixels.clone()),
            Picture::Packed(file) => match crate::dds::levels(file).map(|mut l| l.swap_remove(0)) {
                Ok(l) => (l.width, l.height, l.pixels),
                Err(_) => continue,
            },
        };
        // (it writes them from the last row to the first)
        let bytes = bytes.chunks(width * 4).rev().flatten().copied().collect();
        let image = macroquad::texture::Image { bytes, width: width as u16, height: height as u16 };
        image.export_png(&dir.join(name.replace('|', "_") + ".png").to_string_lossy());
    }
}

/// What becomes of a car.
pub(crate) enum Order {
    Ready(Arc<Shape>),
    NotYet,
    Failed,
}

#[derive(Default)]
pub(crate) struct Workshop {
    /// What is being made, by the key of the car.
    ordered: HashMap<String, mpsc::Receiver<Option<Made>>>,
    /// Made, but not all pictures are on the card.
    unpacking: HashMap<String, Made>,
    /// The car whose making brings a shape: others of that shape wait for it and get their colour then.
    first: HashMap<String, (String, Size)>,
    failed: HashSet<String>,
    /// All shapes whose pictures are on the card, small as they are, for more colours of them.
    shapes: HashMap<String, Arc<Shape>>,
    /// Pictures that may still go to the card in this frame.
    left: usize,
}

impl Workshop {
    pub fn next_frame(&mut self) {
        self.left = 1;
    }

    /// Nobody plays yet: more of them may, and still the window answers.
    pub fn while_loading(&mut self) {
        self.left = 8;
    }

    /// The car `file` in this size and colour, once it is made and its pictures are among `textures`.
    /// It is ordered when first asked for. `now`: do not go on without it.
    pub fn car<T>(
        &mut self,
        file: &str,
        size: Size,
        now: bool,
        textures: &mut HashMap<String, T>,
        upload: &dyn Fn(Picture) -> anyhow::Result<T>,
    ) -> Order {
        let (key, shape) = (size.key(file), size.shape(file));
        let made = |s: &Self, key: &str| s.ordered.contains_key(key) || s.unpacking.contains_key(key);
        if !self.shapes.contains_key(&shape) && !made(self, &key) {
            match self.first.get(&shape).cloned() {
                // (it may be that nobody else asks for that one any more)
                Some((other, its)) if made(self, &its.key(&other)) => {
                    if matches!(self.car(&other, its, now, textures, upload), Order::NotYet) {
                        return Order::NotYet;
                    }
                }
                _ => drop(self.first.insert(shape.clone(), (file.to_string(), size))),
            }
        }
        let known = self.shapes.get(&shape).cloned();
        let maker = file.to_string();
        self.car_of(file, size, now, textures, upload, move || {
            let start = std::time::Instant::now();
            let made = make(size, &maker, known);
            if let (Some(dir), Some(made)) = (&*SHOWN, &made) {
                show(dir, made, start.elapsed());
            }
            made
        })
    }

    /// Nobody asks for the car `key` any more: what was made of it goes, and what is still being made.
    pub fn forget(&mut self, key: &str) {
        self.ordered.remove(key);
        self.unpacking.remove(key);
    }

    /// Nor for any of this shape.
    pub fn forget_shape(&mut self, shape: &str) {
        self.shapes.remove(shape);
        self.first.remove(shape);
    }

    fn car_of<T>(
        &mut self,
        file: &str,
        size: Size,
        now: bool,
        textures: &mut HashMap<String, T>,
        upload: impl Fn(Picture) -> anyhow::Result<T>,
        make: impl FnOnce() -> Option<Made> + Send + 'static,
    ) -> Order {
        let key = size.key(file);
        if self.failed.contains(&key) {
            return Order::Failed;
        }
        if !self.unpacking.contains_key(&key) {
            let ordered = self.ordered.entry(key.clone()).or_insert_with(|| {
                let (tell, told) = mpsc::channel();
                give(Box::new(move || drop(tell.send(catch_unwind(AssertUnwindSafe(make)).ok().flatten()))));
                told
            });
            let made = match (now, ordered) {
                (true, o) => o.recv().unwrap_or(None),
                (false, o) => match o.try_recv() {
                    Err(mpsc::TryRecvError::Empty) => return Order::NotYet,
                    done => done.unwrap_or(None),
                },
            };
            self.ordered.remove(&key);
            let Some(made) = made else {
                eprintln!("{key}: not made, the game's car stays");
                self.failed.insert(key);
                return Order::Failed;
            };
            self.unpacking.insert(key.clone(), made);
        }
        let Some(made) = self.unpacking.get_mut(&key) else { return Order::Failed };
        while let Some((name, picture)) = made.pictures.pop() {
            if textures.contains_key(&name) {
                continue;
            }
            let small = matches!(picture, Picture::Plain([1, 1], _));
            if !now && !small && self.left == 0 {
                made.pictures.push((name, picture));
                return Order::NotYet;
            }
            self.left = self.left.saturating_sub(usize::from(!small));
            match upload(picture) {
                Ok(t) => drop(textures.insert(name, t)),
                Err(e) => eprintln!("{name}: {e:#}"),
            }
        }
        let shape = made.shape.clone();
        self.unpacking.remove(&key);
        // only now: a car of another colour made from it brings no maps and glass of its own
        self.first.remove(&size.shape(file));
        self.shapes.entry(size.shape(file)).or_insert_with(|| shape.clone());
        Order::Ready(shape)
    }
}

/// When each car of ours was last asked for, by its key, and what shape it is.
#[derive(Default)]
pub(crate) struct Asked(HashMap<String, (u64, String)>);

/// Cars and shapes that can go.
#[derive(Default, Debug, PartialEq)]
pub(crate) struct Gone {
    pub cars: Vec<String>,
    pub shapes: Vec<String>,
}

impl Asked {
    /// So many frames, a minute, one is kept that is not seen.
    const LONG: u64 = 60 * 60;

    pub fn note(&mut self, key: &str, shape: impl FnOnce() -> String, frame: u64) {
        match self.0.get_mut(key) {
            Some(a) => a.0 = frame,
            None => drop(self.0.insert(key.to_string(), (frame, shape()))),
        }
    }

    /// Those that nobody asked for in a long time, but for those `in_use`, and the shapes that none of the
    /// others has.
    pub fn tidy(&mut self, frame: u64, in_use: impl Fn(&str) -> bool) -> Gone {
        for (key, a) in &mut self.0 {
            if in_use(key) {
                a.0 = frame;
            }
        }
        let old = self.0.extract_if(|_, a| a.0 + Self::LONG < frame);
        let (cars, mut shapes): (Vec<_>, Vec<_>) = old.map(|(key, a)| (key, a.1)).unzip();
        shapes.sort_unstable();
        shapes.dedup();
        shapes.retain(|s| !self.0.values().any(|a| a.1 == *s));
        Gone { cars, shapes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{Body, Car};

    fn car(colour: u8) -> Size {
        let body = Some(Body { style: "_europe_late".into(), len: 211.0, back: -105.5, height: 0 });
        Size::of(&Car { body, ..Car::empty(0) }, Some(colour)).unwrap()
    }

    #[test]
    fn a_second_colour_has_all_maps_whichever_is_ready_first() {
        const FILE: &str = "Mail_Car_v2.kfm";
        let (mut shop, mut card) = (Workshop::default(), HashMap::new());
        // the first is made, but only one of its pictures is on the card
        while !shop.unpacking.contains_key(&car(1).key(FILE)) {
            shop.next_frame();
            assert!(matches!(shop.car(FILE, car(1), false, &mut card, &|_| Ok(())), Order::NotYet));
        }
        // the second overtakes it
        assert!(matches!(shop.car(FILE, car(3), true, &mut card, &|_| Ok(())), Order::Ready(_)));
        let shape = car(3).shape(FILE);
        for map in ["nrml", "spec", "emsk", "empty", "full"] {
            assert!(card.contains_key(&format!("{shape}|{map}")), "{map}");
        }
        // from now on another colour is one picture
        let before = card.len();
        assert!(matches!(shop.car(FILE, car(4), true, &mut card, &|_| Ok(())), Order::Ready(_)));
        assert_eq!(card.len(), before + 1);
    }

    #[test]
    fn one_shape_is_made_once_for_two_colours() {
        const FILE: &str = "Mail_Car_v2.kfm";
        let (mut shop, mut card) = (Workshop::default(), HashMap::new());
        let ask = |shop: &mut Workshop, card: &mut HashMap<String, ()>, colour| {
            shop.next_frame();
            matches!(shop.car(FILE, car(colour), false, card, &|_| Ok(())), Order::Ready(_))
        };
        assert!(!ask(&mut shop, &mut card, 1) && !ask(&mut shop, &mut card, 3));
        assert_eq!(shop.ordered.len(), 1);
        // the player goes on to the second colour and never asks for the first again
        while !ask(&mut shop, &mut card, 3) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(card.contains_key(&format!("{}|diff", car(3).key(FILE))) && shop.first.is_empty() && shop.ordered.is_empty());
    }

    #[test]
    fn cars_go_that_nobody_wants_and_shapes_with_the_last_of_them() {
        let mut asked = Asked::default();
        for (key, shape, frame) in
            [("red", "coach", 1), ("blue", "coach", 1), ("green", "coach", 5000), ("oil", "tank", 2), ("milk", "milk", 1)]
        {
            asked.note(key, || shape.into(), frame);
        }
        // the milk car is on a train, the green coach was tried on lately
        let sorted = |mut g: Gone| {
            g.cars.sort();
            (g.cars, g.shapes)
        };
        let words = |all: &[&str]| all.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let gone = asked.tidy(6000, |key| key == "milk");
        assert_eq!(sorted(gone), (words(&["blue", "oil", "red"]), words(&["tank"])));
        assert_eq!(asked.tidy(9000, |_| false), Gone { cars: words(&["green"]), shapes: words(&["coach"]) });
        assert_eq!(asked.tidy(9600, |_| false), Gone::default());
        assert_eq!(asked.tidy(9601, |_| false), Gone { cars: words(&["milk"]), shapes: words(&["milk"]) });

        // and what is being made of one that was only tried on
        const FILE: &str = "Mail_Car_v2.kfm";
        let (mut shop, mut card) = (Workshop::default(), HashMap::<String, ()>::new());
        assert!(matches!(shop.car(FILE, car(1), false, &mut card, &|_| Ok(())), Order::NotYet));
        shop.forget(&car(1).key(FILE));
        shop.forget_shape(&car(1).shape(FILE));
        assert!(shop.ordered.is_empty() && shop.unpacking.is_empty() && shop.first.is_empty() && shop.shapes.is_empty());
        assert!(matches!(shop.car(FILE, car(1), true, &mut card, &|_| Ok(())), Order::Ready(_)), "it can be made again");
    }

    #[test]
    fn where_a_car_cannot_be_made_the_games_stays() {
        const FILE: &str = "Mail_Car_v2.kfm";
        let mut shop = Workshop::default();
        let mut card: HashMap<String, ()> = HashMap::new();
        let made = shop.car_of(FILE, car(1), true, &mut card, |_| Ok(()), || panic!("a test"));
        assert!(matches!(made, Order::Failed) && card.is_empty());
        assert!(matches!(shop.car(FILE, car(1), false, &mut card, &|_| Ok(())), Order::Failed), "it is not tried again");
        assert!(matches!(shop.car(FILE, car(2), true, &mut card, &|_| Ok(())), Order::Ready(_)), "the others go on");
    }
}
