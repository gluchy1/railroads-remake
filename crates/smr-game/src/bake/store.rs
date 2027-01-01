//! Baked cars are kept in the game's cache folder: baking one takes a slow machine a second or two,
//! reading it again a few milliseconds. A version of the game whose cars look otherwise bakes its own.
use super::{Baked, Layers};
use crate::steel::Picture;
use crate::wagon_model::Mesh;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, SystemTime};

/// All that a car needs whatever its colour.
pub struct Built {
    /// The meshes as they were given to `bake`, and what goes with them.
    pub meshes: Vec<Mesh>,
    pub baked: Baked,
    /// Other pictures of it, like those of its glass.
    pub more: Vec<Picture>,
}

const START: &[u8; 8] = b"SMRcar02";

/// The car called `name`, made if it is not kept.
pub fn kept(name: &str, make: impl FnOnce() -> Built) -> Built {
    // (tests do not touch the player's folders)
    let folder = if cfg!(test) { None } else { FOLDER.as_deref() };
    kept_in(folder, name, make)
}

/// Raised by hand when anything about the baked cars changes, so that nobody goes on seeing the old ones.
/// A test tells when (`the_cars_look_as_their_number_says`).
const LOOKS: u32 = 3;

/// The folder for this number.
static FOLDER: LazyLock<Option<PathBuf>> = LazyLock::new(|| {
    let top = crate::maps::cache("Cars");
    let own = top.join(format!("looks-{LOOKS}"));
    std::fs::create_dir_all(&own).ok()?;
    let _ = std::fs::write(own.join(USED), START);
    tidy(&top, &own, SystemTime::now());
    Some(own)
});

/// Is the car called `name` there, so that `kept` only reads it?
pub fn is_kept(name: &str) -> bool {
    FOLDER.as_ref().is_some_and(|f| f.join(plain(name)).is_file())
}

/// Its name as that of a file, in small letters: maps and mods write the same car differently, and
/// on some computers that is one file.
fn plain(name: &str) -> String {
    name.to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect()
}

/// Written each time the game starts.
const USED: &str = "used";
/// How long a folder is kept after that, or after one of its cars was read.
const KEPT: Duration = Duration::from_secs(3 * 24 * 60 * 60);

/// Take away what other versions left, but not of one that was used in the last days: it may be running.
/// Nothing goes that we did not write: the folder may lie in one of the player's.
fn tidy(top: &Path, own: &Path, now: SystemTime) {
    let ours = |name: &str| {
        // (those of before 0.1.5 were called after the size and the date of the program)
        let hex = |s: &str| (4..=16).contains(&s.len()) && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        name.split_once('-').is_some_and(|(a, b)| a == "looks" && number(b) || hex(a) && hex(b))
    };
    let of_ours = |file: &Path| is_part(file) || is_car(file);
    let list = |dir: &Path| std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    for old in list(top) {
        let named = old.file_name().and_then(|n| n.to_str()).is_some_and(ours);
        if old == own || !named || !old.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            continue;
        }
        let files = list(&old);
        let used = files.iter().chain([&old]).filter_map(|f| f.metadata().ok()?.modified().ok()).max();
        if used.is_some_and(|t| now.duration_since(t).is_ok_and(|d| d > KEPT)) {
            for file in files.iter().filter(|f| of_ours(f)) {
                let _ = std::fs::remove_file(file);
            }
            // (it stays if there is anything else in it)
            let _ = std::fs::remove_dir(&old);
        }
    }
}

/// Is it one that is being written, or was when the game ended?
fn is_part(file: &Path) -> bool {
    file.extension().is_some_and(|e| e == "part")
}

/// Does it begin as our files do, whatever their version?
fn is_car(file: &Path) -> bool {
    let mut start = [0; 6];
    let read = std::fs::File::open(file).and_then(|mut f| f.read_exact(&mut start));
    read.is_ok() && START.starts_with(&start)
}

fn kept_in(folder: Option<&Path>, name: &str, make: impl FnOnce() -> Built) -> Built {
    /// Of all that is being written, so that two threads never share a file.
    static WRITTEN: AtomicUsize = AtomicUsize::new(0);
    let (name, plain) = (&name.to_ascii_lowercase(), plain(name));
    let file = folder.map(|f| f.join(&plain));
    if let Some(built) = file.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|bytes| read(name, &bytes)) {
        if let Some(file) = &file {
            touch(file);
        }
        return built;
    }
    let built = make();
    if let Some(file) = file {
        // whole or not at all, also when the game is closed in the middle
        let part = file.with_file_name(format!("{plain}.{}-{}.part", std::process::id(), WRITTEN.fetch_add(1, Relaxed)));
        if std::fs::write(&part, write(name, &built)).and_then(|()| put(&part, &file)).is_err() {
            let _ = std::fs::remove_file(&part);
        }
        if let Some(folder) = folder {
            trim(folder, MOST);
        }
    }
    built
}

/// How much is kept, some 45 cars at 5 to 7 MB. A long game needs 20 to 40; all there are, in all
/// lengths and heights, would be 1.5 GB.
const MOST: u64 = 300 << 20;

/// It was used now.
fn touch(file: &Path) {
    if let Ok(f) = std::fs::OpenOptions::new().append(true).open(file) {
        let _ = f.set_modified(SystemTime::now());
    }
}

/// Let those go that were not used for the longest time, until the others are not more than `most`.
/// What others write just now stays, and so does all that is not ours.
fn trim(folder: &Path, most: u64) {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let known = |e: std::fs::DirEntry| {
        let m = e.metadata().ok().filter(|m| m.is_file() && m.len() > START.len() as u64)?;
        Some((m.modified().ok()?, m.len(), e.path()))
    };
    let (parts, mut all): (Vec<_>, Vec<_>) = files.filter_map(known).partition(|f| is_part(&f.2));
    let left = |f: &&(SystemTime, u64, PathBuf)| f.0.elapsed().is_ok_and(|d| d > KEPT);
    for (.., file) in parts.iter().filter(left) {
        let _ = std::fs::remove_file(file);
    }
    all.sort();
    let mut sum: u64 = all.iter().map(|f| f.1).sum();
    for (_, size, file) in all {
        if sum <= most {
            return;
        }
        if is_car(&file) && std::fs::remove_file(file).is_ok() {
            sum -= size;
        }
    }
}

/// `part` takes the place of `file`. Windows refuses that while another thread or another game reads
/// the old one, which does not take long.
fn put(part: &Path, file: &Path) -> std::io::Result<()> {
    for wait in [1, 4, 16, 64, 128] {
        if std::fs::rename(part, file).is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(wait));
    }
    std::fs::rename(part, file)
}

/// FNV-1a over words: enough to tell a file that is cut or damaged.
fn sum(bytes: &[u8]) -> u64 {
    let (words, rest) = bytes.as_chunks::<8>();
    let all = words.iter().map(|w| u64::from_le_bytes(*w)).chain(rest.iter().map(|&b| u64::from(b)));
    all.fold(0xcbf2_9ce4_8422_2325, |h, v| (h ^ v).wrapping_mul(0x100_0000_01b3))
}

/// The name of the car, all of it, and at the end the sum of what stands before.
fn write(name: &str, b: &Built) -> Vec<u8> {
    let mut out = START.to_vec();
    let mut put = |bytes: &[u8]| {
        out.extend((bytes.len() as u32).to_le_bytes());
        out.extend(bytes);
    };
    put(name.as_bytes());
    put(&[b.meshes.len() as u8, b.more.len() as u8]);
    for m in &b.meshes {
        let numbers = |v: &mut dyn Iterator<Item = f32>| v.flat_map(f32::to_le_bytes).collect::<Vec<u8>>();
        put(&numbers(&mut m.positions.iter().flatten().copied()));
        put(&numbers(&mut m.normals.iter().flatten().copied()));
        put(&numbers(&mut m.uvs.iter().flatten().copied()));
        put(&m.triangles.iter().flatten().flat_map(|i| i.to_le_bytes()).collect::<Vec<u8>>());
    }
    let packed = |p: &Picture| if let Picture::Packed(f) = p { f.clone() } else { Vec::new() };
    let Baked { layers, normal, shine, mirror } = &b.baked;
    for file in [&layers.first, &layers.second, &packed(normal), &packed(shine), &packed(mirror)] {
        put(file);
    }
    for p in &b.more {
        put(&packed(p));
    }
    out.extend(sum(&out).to_le_bytes());
    out
}

fn read(name: &str, bytes: &[u8]) -> Option<Built> {
    let (bytes, own) = bytes.split_last_chunk::<8>()?;
    let mut rest = bytes.strip_prefix(START).filter(|_| sum(bytes) == u64::from_le_bytes(*own))?;
    fn take<'a>(rest: &mut &'a [u8]) -> Option<&'a [u8]> {
        let (long, after) = rest.split_first_chunk::<4>()?;
        let (own, after) = after.split_at_checked(u32::from_le_bytes(*long) as usize)?;
        *rest = after;
        Some(own)
    }
    fn groups<const N: usize>(bytes: &[u8]) -> Option<Vec<[f32; N]>> {
        let all: Vec<f32> = bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
        (bytes.len().is_multiple_of(4 * N) && all.iter().all(|v| v.is_finite())).then(|| all.as_chunks::<N>().0.to_vec())
    }
    if take(&mut rest)? != name.as_bytes() {
        return None;
    }
    let &[count, others] = take(&mut rest)? else { return None };
    let mut meshes = Vec::new();
    for _ in 0..count {
        let (positions, normals, uvs) = (groups(take(&mut rest)?)?, groups(take(&mut rest)?)?, groups(take(&mut rest)?)?);
        let corners: Vec<u32> = take(&mut rest)?.as_chunks::<4>().0.iter().map(|b| u32::from_le_bytes(*b)).collect();
        let n = positions.len();
        if normals.len() != n || uvs.len() != n || corners.iter().any(|&i| i as usize >= n) {
            return None;
        }
        meshes.push(Mesh { positions, normals, uvs, triangles: corners.as_chunks::<3>().0.to_vec() });
    }
    let mut picture = || take(&mut rest).map(<[u8]>::to_vec);
    let layers = Layers { first: picture()?, second: picture()? };
    let [normal, shine, mirror] = [picture()?, picture()?, picture()?];
    let whole = |f: &[u8]| crate::dds::readable(f);
    if ![&layers.first, &normal, &shine, &mirror].into_iter().all(|f| whole(f)) || !layers.second.is_empty() && !whole(&layers.second) {
        return None;
    }
    let glass = |_| Some(Picture::Packed(take(&mut rest).filter(|f| whole(f))?.to_vec()));
    let more = (0..others).map(glass).collect::<Option<Vec<_>>>()?;
    let [normal, shine, mirror] = [normal, shine, mirror].map(Picture::Packed);
    Some(Built { meshes, baked: Baked { layers, normal, shine, mirror }, more })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(c: u8) -> Vec<u8> {
        crate::dds::pack(8, 8, &[c, 40, 60, 255].repeat(64))
    }

    /// A small car whose pictures are all of the shade `c`.
    fn car(c: u8) -> Built {
        let mut mesh = Mesh::default();
        crate::bake::shapes::block(&mut mesh, macroquad::math::Vec3::ONE, macroquad::math::Vec3::ONE, [1.0, 0.0]);
        let packed = || Picture::Packed(picture(c));
        let layers = Layers { first: picture(c), second: Vec::new() };
        let baked = Baked { layers, normal: packed(), shine: packed(), mirror: packed() };
        Built { meshes: vec![mesh, Mesh::default()], baked, more: vec![packed(), packed()] }
    }

    /// A folder for a test, empty.
    fn place(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("smr-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_car_is_kept_whole_and_made_again_where_the_file_is_broken() {
        const NAME: &str = "a|car 1.5";
        let folder = place("baked");
        let made = std::cell::Cell::new(0);
        let ask = || {
            let b = kept_in(Some(&folder), NAME, || {
                made.set(made.get() + 1);
                car(1)
            });
            (write(NAME, &b) == write(NAME, &car(1)), made.get())
        };
        assert_eq!([ask(), ask()], [(true, 1); 2]);
        let file = folder.join("a_car_1.5");
        let whole = std::fs::read(&file).unwrap();
        // in the middle, between the two pictures of the glass, before the sum; one bit; that of another car
        let last = picture(1).len() + 4;
        let mut spot = whole.clone();
        spot[whole.len() / 2] ^= 1;
        let another = write("a_car|1.5", &car(1));
        let cuts = [whole.len() / 2, 9, whole.len() - 8 - last, whole.len() - 8].map(|n| whole[..n].to_vec());
        for broken in cuts.into_iter().chain([spot, another, b"something else".to_vec()]) {
            std::fs::write(&file, broken).unwrap();
            let before = made.get();
            assert_eq!(ask(), (true, before + 1));
        }
        assert_eq!(std::fs::read(&file).unwrap(), whole);
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// Their names differ after the last dot alone.
    #[test]
    fn cars_made_at_once_do_not_mix() {
        let folder = place("baked-at-once");
        let names = ["Mail_Car.kfm|_a|211|-105.5|0", "Mail_Car.kfm|_a|211|-105.5|1", "Mail_Car.kfm|_a|211|-105.75|0"];
        std::thread::scope(|s| {
            for k in 0..6u8 {
                let (folder, at) = (&folder, usize::from(k % 3));
                s.spawn(move || (0..20).for_each(|_| drop(kept_in(Some(folder), names[at], || car(at as u8)))));
            }
        });
        for (c, name) in names.iter().enumerate() {
            let b = kept_in(Some(&folder), name, || panic!("{name} is kept"));
            assert!(write(name, &b) == write(name, &car(c as u8)), "{name}");
        }
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 3, "no parts are left");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn only_what_other_versions_left_days_ago_goes() {
        let top = place("baked-tidy");
        let folder = |name: &str, files: &[(&str, &[u8])]| {
            std::fs::create_dir_all(top.join(name)).unwrap();
            files.iter().for_each(|(f, bytes)| std::fs::write(top.join(name).join(f), bytes).unwrap());
        };
        let car = write("car", &car(1));
        for name in ["f00d00-19b6fe1c0a0", "f00d01-19b6fe1c0a0", "looks-3"] {
            folder(name, &[("car", &car), (USED, START), ("car.1-2.part", b"SM")]);
        }
        folder("f00d02-19b6fe1c0a0", &[("car", &car), ("letter.txt", b"mine")]);
        folder("Photos", &[("car", &car)]);
        folder("2024-holidays", &[("a.jpg", b"mine")]);
        std::fs::write(top.join("f00d03-19b6fe1c0a0"), b"a file").unwrap();
        let there = |name: &str| top.join(name).exists();
        let own = top.join("f00d01-19b6fe1c0a0");
        tidy(&top, &own, SystemTime::now());
        assert!(there("f00d00-19b6fe1c0a0"), "used today");
        tidy(&top, &own, SystemTime::now() + KEPT * 2);
        assert!(!there("looks-3") && !there("f00d00-19b6fe1c0a0") && there("f00d01-19b6fe1c0a0/car"));
        assert!(
            there("f00d02-19b6fe1c0a0/letter.txt") && there("Photos/car") && there("2024-holidays/a.jpg") && there("f00d03-19b6fe1c0a0")
        );
        std::fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn the_cars_not_used_for_the_longest_time_make_room() {
        let folder = place("baked-room");
        let ask = |name: &str| drop(kept_in(Some(&folder), name, || car(1)));
        let long_ago = |name: &str, hours: u64| {
            let f = std::fs::OpenOptions::new().append(true).open(folder.join(name)).unwrap();
            f.set_modified(SystemTime::now() - Duration::from_secs(hours * 3600)).unwrap();
        };
        std::fs::write(folder.join(USED), START).unwrap();
        // one that is being written, one that was left, and something else
        for name in ["e.1-1.part", "f.1-2.part", "letter"] {
            std::fs::write(folder.join(name), [7; 50]).unwrap();
        }
        ["f.1-2.part", "letter"].iter().for_each(|n| long_ago(n, 100));
        for (k, name) in ["a", "b", "c", "d"].into_iter().enumerate() {
            ask(name);
            long_ago(name, 10 - k as u64);
        }
        // (one file however it is written)
        assert_eq!(folder.join(plain("A")), folder.join("a"));
        kept_in(Some(&folder), "A", || panic!("it is kept"));
        // the oldest is read again
        ask("a");
        let one = std::fs::metadata(folder.join("a")).unwrap().len();
        trim(&folder, one * 2 + 50);
        let there = ["a", "b", "c", "d", USED, "e.1-1.part", "f.1-2.part", "letter"].map(|n| folder.join(n).exists());
        assert_eq!(there, [true, false, false, true, true, true, false, true]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    /// What all that makes a baked car says, without comments, spaces and tests. (The cars themselves are not
    /// compared: they come out a little different on each kind of computer.)
    fn sum_of_the_cars() -> u64 {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files: Vec<PathBuf> = ["", "bake", "goods"]
            .iter()
            .flat_map(|d| std::fs::read_dir(src.join(d)).unwrap().map(|e| e.unwrap().path()))
            .filter(|f| f.extension().is_some_and(|e| e == "rs"))
            .collect();
        files.sort();
        let mut all = Vec::new();
        for file in files {
            let name = file.file_name().unwrap().to_str().unwrap();
            let text = std::fs::read_to_string(&file).unwrap();
            let own = ["dds.rs", "raise.rs", "wagon_model.rs", "freight_model.rs", "car_glass.rs"].contains(&name);
            if ["store.rs", "render_model.rs"].contains(&name)
                || !own && !text.contains("bake::") && !file.parent().unwrap().ends_with("bake")
            {
                continue;
            }
            let text = text.split("#[cfg(test)]\nmod tests").next().unwrap().split("#[cfg(test)]\r\nmod tests").next().unwrap();
            // of those that put the cars into the game only what says which and how high
            let parts = match name {
                "steel.rs" if !file.parent().unwrap().ends_with("goods") => {
                    vec![
                        between(text, "const FIRST_ROOFS", "/// Which cars go"),
                        between(text, "fn raise(", "/// The freight cars sold"),
                        between(text, "fn make(", "/// What is seen in place"),
                    ]
                }
                "freight.rs" | "shown.rs" => vec![between(text, "use ", "fn dress")],
                _ => vec![text],
            };
            for line in parts.into_iter().flat_map(str::lines) {
                let code = if line.trim_start().starts_with("//") { "" } else { line.split(" // ").next().unwrap() };
                all.extend(code.bytes().filter(|b| !b.is_ascii_whitespace()));
            }
        }
        sum(&all)
    }

    fn between<'a>(text: &'a str, from: &str, to: &str) -> &'a str {
        let a = text.find(from).unwrap_or_else(|| panic!("{from}"));
        &text[a..a + text[a..].find(to).unwrap_or_else(|| panic!("{to}"))]
    }

    #[test]
    fn the_cars_look_as_their_number_says() {
        const SUM: u64 = 0x5badd65d6a699d28;
        let now = sum_of_the_cars();
        assert_eq!(now, SUM, "Do cars look otherwise now? Then raise LOOKS. In any case put {now:#x} here.");
    }
}
