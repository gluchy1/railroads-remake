//! Mods that came as an installer for Windows (NSIS, which the game's own holiday scenario and the
//! larger mods used). Such a program put into the folder with mods is never run: its files are
//! unpacked, and its script is followed as far as it lays out files and adds to the game's lists. The
//! outcome is a mod like any other, kept where the system has what can be made again. The changed lists
//! become `Lists`, with only what the installer adds, so that mods get along.

use crate::files;
use crate::lists;
use crate::world::read_xml;
use anyhow::{Context, Result, bail, ensure};
use smr_data::{DecodePolicy, XmlElement, parse_xml};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::UNIX_EPOCH;

/// The kinds of files a mod has; the rest stays in the installer.
const KINDS: [&str; 14] = ["xml", "tga", "dds", "nif", "kf", "kfm", "mp3", "wav", "bik", "ani", "txt", "fpk", "ini", "str"];

/// The folders of a mod for the original.
const PARTS: [&str; 4] = ["CustomAssets", "UserMaps", "Assets", "Resource"];

/// Goes up when the same installer would be unpacked in another way.
const VERSION: u32 = 1;

/// No mod is larger than this, unpacked; no head of an installer, and no more memory for its archive.
const LARGEST: u64 = 4 << 30;
const HEAD: u32 = 64 << 20;
const WINDOW: u32 = 128 << 20;

/// Steps after which a script counts as one that never ends, how long its texts may get, and how
/// much of all kinds it may leave in memory.
const STEPS: usize = 5_000_000;
const TEXT: usize = 8 << 10;
const KEEP: usize = 256 << 20;

/// Where in its head an installer says which step it starts with.
const START: usize = 108;

/// How deep in the folder with mods an installer may lie.
const DEPTH: u32 = 2;

/// Where the script puts the mod, and where it finds the game, in its own texts.
const HERE: &str = "\u{1}mod";
const GAME: &str = "\u{1}game";

#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Stored,
    Lzma,
    Deflate,
}

/// Counts what is read from the installer, for the bar that shows how far it is.
struct Counted<'a, R> {
    from: R,
    read: u64,
    size: u64,
    done: &'a AtomicU32,
}

impl<R: Read> Read for Counted<'_, R> {
    fn read(&mut self, to: &mut [u8]) -> std::io::Result<usize> {
        let n = self.from.read(to)?;
        self.read += n as u64;
        self.done.store((self.read * 1000 / self.size.max(1)).min(1000) as u32, Ordering::Relaxed);
        Ok(n)
    }
}

fn number(from: &mut impl Read) -> Result<u32> {
    let mut b = [0; 4];
    from.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

/// What is packed in `from`, unpacked.
fn opened<'a>(how: How, mut from: impl Read + 'a) -> Result<Box<dyn Read + 'a>> {
    Ok(match how {
        How::Stored => Box::new(from),
        How::Deflate => Box::new(flate2::read::DeflateDecoder::new(from)),
        How::Lzma => {
            let mut head = [0; 5];
            from.read_exact(&mut head)?;
            let window = u32::from_le_bytes([head[1], head[2], head[3], head[4]]);
            ensure!(window <= WINDOW, "it needs too much memory");
            Box::new(lzma_rust2::LzmaReader::new_with_props(from, u64::MAX, head[0], window, None)?)
        }
    })
}

/// An installer, its head read.
struct Setup {
    path: PathBuf,
    size: u64,
    /// Everything in one stream, the head first.
    solid: bool,
    how: How,
    /// Where the stream begins, or the first file after the head.
    at: u64,
    head: Vec<u8>,
}

/// Where the head of an NSIS installer begins in the file, if it is one.
fn beginning(file: &mut File) -> Option<u64> {
    let mut b = [0; 16];
    for k in 0..16_384 {
        file.seek(SeekFrom::Start(k * 512)).ok()?;
        file.read_exact(&mut b).ok()?;
        // (the rest of the name is in the next field)
        if b[4..] == *b"\xEF\xBE\xAD\xDENullsoft" {
            return Some(k * 512);
        }
    }
    None
}

impl Setup {
    fn open(path: &Path) -> Result<Self> {
        let mut file = File::open(path)?;
        let size = file.metadata()?.len();
        let first = beginning(&mut file).context("it is not an installer this game can read")?;
        file.seek(SeekFrom::Start(first + 20))?;
        let len = number(&mut file)?;
        ensure!((100..=HEAD).contains(&len), "its head is damaged");
        let begin = first + 28;
        file.seek(SeekFrom::Start(begin))?;
        let mut b = [0; 12];
        file.read_exact(&mut b)?;
        let lzma = |b: &[u8]| b[0] == 0x5D && b[1] == 0 && b[2] == 0;
        let packed = |b: &[u8]| {
            ensure!(!(b[0] == b'1' && b[1] < 14) && !(b[0] <= 1 && lzma(&b[1..])), "it is packed in a way this game cannot read");
            Ok(if lzma(b) { How::Lzma } else { How::Deflate })
        };
        let block = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        let (solid, how) = match block {
            _ if block == len => (false, How::Stored),
            // (a window of 8 MB looks like the length of a block)
            _ if b[3] == 0x80 && !lzma(&b) => (false, packed(&b[4..])?),
            _ => (true, packed(&b)?),
        };
        let mut s = Self { path: path.to_path_buf(), size, solid, how, at: begin, head: vec![0; len as usize] };
        file.seek(SeekFrom::Start(if solid { begin } else { begin + 4 }))?;
        let mut from = opened(how, BufReader::new(file))?;
        if solid {
            ensure!(number(&mut from)? == len, "its head is damaged");
        } else {
            s.at = begin + 4 + u64::from(block & 0x7FFF_FFFF);
        }
        from.read_exact(&mut s.head).context("its head is damaged")?;
        Ok(s)
    }

    fn u32(&self, at: usize) -> Result<u32> {
        let b = self.head.get(at..at + 4).context("its head is damaged")?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    /// Where a table of the head begins, and how many rows it has: 1 sections, 2 steps, 3 texts,
    /// 4 languages.
    fn table(&self, k: usize) -> Result<(usize, usize)> {
        Ok((self.u32(4 + 8 * k)? as usize, self.u32(8 + 8 * k)? as usize))
    }

    /// Writes the files wanted, each under all the names it is to have.
    fn unpack(&self, mut wanted: Vec<(u32, Vec<PathBuf>)>, done: &AtomicU32) -> Result<()> {
        wanted.sort_by_key(|w| w.0);
        let mut left = LARGEST;
        let mut write = |from: &mut dyn Read, len: Option<u64>, to: &[PathBuf]| -> Result<()> {
            let (first, others) = to.split_first().context("a file without a name")?;
            std::fs::create_dir_all(first.parent().context("a file without a folder")?)?;
            let most = len.unwrap_or(left).min(left);
            let mut out = File::create(first)?;
            let n = std::io::copy(&mut from.take(most), &mut out)?;
            out.flush()?;
            ensure!(len.is_none_or(|len| n == len) && n < left, "it is damaged or too large");
            left -= n;
            for o in others {
                std::fs::create_dir_all(o.parent().context("a file without a folder")?)?;
                left = left.checked_sub(std::fs::copy(first, o)?).context("it is too large")?;
            }
            Ok(())
        };
        let mut file = File::open(&self.path)?;
        file.seek(SeekFrom::Start(self.at))?;
        if self.solid {
            let from = Counted { from: BufReader::new(file), read: self.at, size: self.size, done };
            let mut from = opened(self.how, from)?;
            let mut at = 0;
            let skip = |from: &mut dyn Read, n: u64| -> Result<()> {
                ensure!(std::io::copy(&mut from.take(n), &mut std::io::sink())? == n, "it ends too early");
                Ok(())
            };
            skip(&mut from, 4 + self.head.len() as u64)?;
            for (offset, to) in wanted {
                let offset = u64::from(offset);
                skip(&mut from, offset.checked_sub(at).context("its files overlap")?)?;
                let len = u64::from(number(&mut from)?);
                write(&mut from, Some(len), &to)?;
                at = offset + 4 + len;
            }
        } else {
            for (offset, to) in wanted {
                let at = self.at + u64::from(offset);
                file.seek(SeekFrom::Start(at))?;
                let len = number(&mut file)?;
                let (packed, len) = (len >> 31 == 1, u64::from(len & 0x7FFF_FFFF));
                let part = BufReader::new((&mut file).take(len));
                write(&mut opened(if packed { self.how } else { How::Stored }, part)?, (!packed).then_some(len), &to)?;
                done.store((at * 1000 / self.size.max(1)).min(1000) as u32, Ordering::Relaxed);
            }
        }
        Ok(())
    }
}

/// A list of the game as the script has it.
struct List {
    path: String,
    tree: XmlElement,
}

/// What the script has done so far.
struct Script<'a> {
    setup: &'a Setup,
    game: &'a [PathBuf],
    texts: usize,
    languages: usize,
    vars: HashMap<u32, String>,
    stack: Vec<String>,
    /// Which file of the archive goes where; the last one of a name counts.
    files: BTreeMap<String, (String, u32)>,
    lists: BTreeMap<String, List>,
    /// The list that is open and the element chosen in it, child by child.
    now: Option<(String, Vec<usize>)>,
    made: Vec<XmlElement>,
    failed: bool,
    steps: usize,
    kept: usize,
}

/// `…\CustomAssets\XML\RRT_Trains.xml` from the mod's folder on, for a path the script gives. What it
/// puts into the game's own folder goes there as well.
fn below(path: &str) -> Option<String> {
    // (some scripts write two strokes for one)
    let path = path.strip_prefix(HERE).or_else(|| path.strip_prefix(GAME))?;
    let parts: Vec<&str> = path.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    Some(parts.join("\\"))
}

/// The path as one folder and file of the mod; None when it would lead out of it.
fn target(top: &Path, name: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = name.split('\\').collect();
    let plain = |n: &&str| {
        !n.is_empty() && !n.contains([':', '\0', '<', '>', '|', '"', '?', '*', '/']) && !n.ends_with(['.', ' ']) && !n.starts_with(' ')
    };
    let kind = parts.last()?.rsplit_once('.')?.1;
    let known = PARTS.iter().any(|p| p.eq_ignore_ascii_case(parts[0])) && KINDS.iter().any(|k| k.eq_ignore_ascii_case(kind));
    (known && parts.len() > 1 && parts.iter().all(plain)).then(|| parts.iter().fold(top.to_path_buf(), |p, n| p.join(n)))
}

/// A list of the game itself, without mods. `game`: its folders, the patch first.
fn of_game(game: &[PathBuf], path: &str) -> Option<XmlElement> {
    let path = path.replace('\\', "/");
    if path.split('/').any(|p| p == "..") {
        return None;
    }
    let found = game.iter().map(|d| d.join(&path)).find(|p| p.is_file())?;
    list_in(&found)
}

/// The list in a file; the names in it without the schema that some have in front.
fn list_in(path: &Path) -> Option<XmlElement> {
    fn bare(e: &mut XmlElement) {
        if let Some((_, name)) = e.name.split_once('}') {
            e.name = name.to_string();
        }
        e.children.iter_mut().for_each(bare);
    }
    let mut tree = read_xml(path).ok()?.tree;
    bare(&mut tree);
    Some(tree)
}

/// The elements a path like `//Names/RRTTrains/TextKey/Tag[text()='TAG_NAME_GP7']` leads to: the first.
fn found(tree: &XmlElement, path: &str) -> Option<Vec<usize>> {
    let path = path.trim_start_matches('/');
    let (path, text) = match path.split_once("[text()='") {
        Some((path, text)) => (path, Some(text.strip_suffix("']")?)),
        None => (path, None),
    };
    fn walk(e: &XmlElement, steps: &[&str], text: Option<&str>, at: &mut Vec<usize>) -> bool {
        let Some((step, rest)) = steps.split_first() else { return text.is_none_or(|t| e.text == t) };
        for (k, c) in e.children.iter().enumerate().filter(|(_, c)| c.name == *step) {
            at.push(k);
            if walk(c, rest, text, at) {
                return true;
            }
            at.pop();
        }
        false
    }
    let steps: Vec<&str> = path.split('/').collect();
    let mut at = Vec::new();
    (*steps.first()? == tree.name && walk(tree, &steps[1..], text, &mut at)).then_some(at)
}

fn at<'a>(tree: &'a mut XmlElement, path: &[usize]) -> Option<&'a mut XmlElement> {
    path.iter().try_fold(tree, |e, &k| e.children.get_mut(k))
}

/// An element as a script writes it, where "&" may stand for itself.
fn element(text: &str) -> Option<XmlElement> {
    let mut safe = String::with_capacity(text.len());
    for (k, c) in text.char_indices() {
        safe.push(c);
        let name = text[k + 1..].split(';').next().unwrap_or("").trim_start_matches('#');
        if c == '&' && (name.is_empty() || name.len() > 6 || !name.chars().all(|c| c.is_ascii_alphanumeric())) {
            safe += "amp;";
        }
    }
    parse_xml("installer", safe.as_bytes(), DecodePolicy::ObservedGame).ok().map(|x| x.tree)
}

/// A whole number as the scripts have it: what does not look like one is 0.
fn whole(s: &str) -> i64 {
    let s = s.trim();
    let end = s.char_indices().position(|(k, c)| !(c.is_ascii_digit() || k == 0 && c == '-')).unwrap_or(s.len());
    s[..end].parse().unwrap_or(0)
}

impl<'a> Script<'a> {
    fn new(setup: &'a Setup, game: &'a [PathBuf]) -> Result<Self> {
        let (texts, languages) = (setup.table(3)?.0, setup.table(4)?.0);
        ensure!(setup.head.get(texts..texts + 4).is_some_and(|b| b[1] != 0), "it is of a newer kind");
        let vars = HashMap::from([(21, HERE.to_string()), (22, HERE.to_string())]);
        Ok(Self {
            setup,
            game,
            texts,
            languages,
            vars,
            stack: Vec::new(),
            files: BTreeMap::new(),
            lists: BTreeMap::new(),
            now: None,
            made: Vec::new(),
            failed: false,
            steps: 0,
            kept: 0,
        })
    }

    /// The text at that place of the table, with the values of its variables.
    fn text(&self, at: u32) -> String {
        self.text_in(at as i32, 0)
    }

    fn text_in(&self, at: i32, depth: u32) -> String {
        let head = &self.setup.head;
        let at = match usize::try_from(at) {
            Ok(at) => at,
            // (a text of the language, by its number)
            Err(_) => match self.setup.u32(self.languages + 10 + 4 * (-1 - i64::from(at)) as usize) {
                Ok(at) => at as usize,
                Err(_) => return String::new(),
            },
        };
        let mut b = head.get(self.texts + at..).unwrap_or(&[]).iter().copied();
        let mut out = String::new();
        while let Some(c) = b.next().filter(|&c| c != 0 && out.len() < TEXT) {
            match c {
                252 => out.extend(b.next().map(letter)),
                253..=255 => {
                    let (Some(low), Some(high)) = (b.next(), b.next()) else { break };
                    let k = u32::from(high & 0x7F) << 7 | u32::from(low & 0x7F);
                    match c {
                        253 => out += self.vars.get(&k).map_or("", String::as_str),
                        // the player's documents: the only folder of the system a mod goes to
                        254 => out += "\u{1}documents",
                        _ if depth < 4 => out += &self.text_in(-1 - k as i32, depth + 1),
                        _ => {}
                    }
                }
                c => out.push(letter(c)),
            }
        }
        match out.split_once("\\Sid Meier's Railroads!") {
            Some((before, rest)) if before.starts_with("\u{1}documents") => format!("{HERE}{rest}"),
            _ => out,
        }
    }

    /// Follows what the installer does when it starts, then the parts of the installation that are
    /// ticked by then.
    fn run(&mut self) -> Result<()> {
        let (at, n) = self.setup.table(1)?;
        let steps = self.setup.table(2)?;
        if let Ok(start) = usize::try_from(self.setup.u32(START)? as i32) {
            // (whether it would go on does not matter: it may ask for what is not on this computer)
            self.follow(steps, start, 0)?;
        }
        let size = steps.0.checked_sub(at).filter(|_| n > 0).context("it installs nothing")? / n;
        ensure!(size >= 24, "its head is damaged");
        for k in 0..n {
            let (ticked, code) = (self.setup.u32(at + k * size + 8)? & 1 == 1, self.setup.u32(at + k * size + 12)? as i32);
            if ticked && code >= 0 && !self.follow(steps, code as usize, 0)? {
                break;
            }
        }
        Ok(())
    }

    /// Follows the steps from `at` to where they return; false when the script gives up.
    fn follow(&mut self, steps: (usize, usize), mut at: usize, depth: u32) -> Result<bool> {
        ensure!(depth < 64, "its script never ends");
        while at < steps.1 {
            self.steps += 1;
            ensure!(self.steps < STEPS, "its script never ends");
            let mut row = [0; 7];
            for (k, r) in row.iter_mut().enumerate() {
                *r = self.setup.u32(steps.0 + at * 28 + k * 4)?;
            }
            let [what, a, b, c, d, ..] = row;
            at += 1;
            let mut to = 0;
            match what {
                1 => return Ok(true),
                2 => to = a,
                3 | 4 => return Ok(false),
                5 if a > 0 && (a as usize) <= steps.1 => {
                    if !self.follow(steps, a as usize - 1, depth + 1)? {
                        return Ok(false);
                    }
                }
                // the folder that files go to from now on
                11 if b != 0 => {
                    let dir = self.text(a);
                    self.vars.insert(22, dir);
                }
                12 => to = if self.is_there(&self.text(a)) { b } else { c },
                13 if a == 2 => self.failed = whole(&self.text(b)) != 0,
                14 if c == 2 => {
                    to = if self.failed { a } else { b };
                    self.failed &= d != 0;
                }
                20 => {
                    let name = self.text(b);
                    let name = if name.contains('\\') { name } else { format!("{}\\{name}", self.vars[&22]) };
                    if let Some(name) = below(&name) {
                        self.keep(name.len())?;
                        self.files.insert(name.to_lowercase(), (name, c));
                    }
                }
                25 => {
                    let text: Vec<char> = self.text(b).chars().collect();
                    let len = |n: i64| if n < 0 { (text.len() as i64 + n).max(0) as usize } else { n as usize };
                    let from = len(whole(&self.text(d))).min(text.len());
                    let most = if self.text(c).is_empty() { text.len() } else { len(whole(&self.text(c))) };
                    self.vars.insert(a, text[from..].iter().take(most).collect());
                }
                26 => to = if self.text(a).to_lowercase() == self.text(b).to_lowercase() { c } else { d },
                28 => {
                    to = match whole(&self.text(a)).cmp(&whole(&self.text(b))) {
                        std::cmp::Ordering::Equal => c,
                        std::cmp::Ordering::Less => d,
                        std::cmp::Ordering::Greater => row[5],
                    }
                }
                31 if c != 0 => {
                    let n = self.stack.len();
                    if let Some(k) = n.checked_sub(1 + c as usize) {
                        self.stack.swap(n - 1, k);
                    }
                }
                31 if b != 0 => {
                    let top = self.stack.pop().unwrap_or_default();
                    self.vars.insert(a, top);
                }
                31 => {
                    let text = self.text(a);
                    self.keep(text.len())?;
                    self.stack.push(text);
                }
                44 => self.call(&self.text(a), &self.text(b)),
                46 => {
                    self.keep(4 << 20)?;
                    self.copy(&self.text(a), &self.text(b));
                }
                // where the game is, as its own installer has written down
                52 => {
                    let game = format!("{}\\{}", self.text(c), self.text(d)).to_lowercase().contains("railroads");
                    self.failed |= !game;
                    self.vars.insert(a, if game { GAME.into() } else { String::new() });
                }
                _ => {}
            }
            if to != 0 {
                // (a step below zero is one a variable names, which these scripts do without)
                at = usize::try_from(to as i32).ok().context("its script cannot be followed")? - 1;
            }
        }
        Ok(true)
    }

    /// Counts what stays in memory.
    fn keep(&mut self, size: usize) -> Result<()> {
        self.kept += size + 64;
        ensure!(self.kept < KEEP, "it needs too much memory");
        Ok(())
    }

    fn is_there(&self, path: &str) -> bool {
        if let Some(path) = path.strip_prefix(GAME) {
            return !path.contains("..") && self.game.iter().any(|d| d.join(path.trim_matches('\\').replace('\\', "/")).exists());
        }
        below(path).is_some_and(|p| {
            let p = p.trim_end_matches("*.*").trim_end_matches('\\').to_lowercase();
            let inside = |k: &String| *k == p || k.strip_prefix(&p).is_some_and(|rest| rest.starts_with('\\'));
            self.files.keys().chain(self.lists.keys()).any(inside)
        })
    }

    /// A list of the game copied to the mod, to be changed there.
    fn copy(&mut self, from: &str, to: &str) {
        let name = from.rsplit('\\').next().unwrap_or("").to_string();
        let tree = from.strip_prefix(GAME).and_then(|p| of_game(self.game, p.trim_matches('\\')));
        match below(to).zip(tree) {
            Some((to, tree)) => {
                let path = format!("{to}\\{name}");
                self.lists.insert(path.to_lowercase(), List { path, tree });
            }
            None => self.failed = true,
        }
    }

    /// A function of the plugin that edits XML; it takes what it needs off the stack and leaves
    /// what came of it there, 0 for good.
    fn call(&mut self, library: &str, function: &str) {
        if !library.to_lowercase().ends_with("\\xml.dll") {
            return;
        }
        let mut now = self.now.take();
        let tree = now.as_ref().and_then(|n| self.lists.get_mut(&n.0)).map(|l| &mut l.tree);
        let made = |id: Option<String>, made: &[XmlElement]| made.get(usize::try_from(whole(&id?)).ok()?.checked_sub(1)?).cloned();
        let name_of =
            |tree: Option<&mut XmlElement>, path: &[usize]| tree.and_then(|t| at(t, path)).map_or(String::new(), |e| e.name.clone());
        let mut good = false;
        let mut said = None;
        match function {
            "_LoadFile" => {
                let key = self.stack.pop().and_then(|p| below(&p)).map(|p| p.to_lowercase());
                now = key.filter(|k| self.lists.contains_key(k)).map(|k| (k, Vec::new()));
                good = now.is_some();
            }
            "_Unload" => return,
            "_SaveFile" => good = self.stack.pop().is_some(),
            "_RootElement" => {
                if let Some(n) = &mut now {
                    n.1.clear();
                    good = true;
                }
                said = Some(name_of(tree, &[]));
            }
            "_XPathNode" => {
                let path = self.stack.pop().unwrap_or_default();
                if let Some((n, to)) = now.as_mut().zip(tree.and_then(|t| found(t, &path))) {
                    n.1 = to;
                    good = true;
                }
            }
            "_CreateNode" => {
                let new = self.stack.pop().and_then(|t| element(&t));
                good = new.is_some();
                self.made.extend(new);
                self.stack.push(if good { self.made.len().to_string() } else { "0".into() });
                self.now = now;
                return;
            }
            "_InsertEndChild" | "_ReplaceNode" => {
                let new = made(self.stack.pop(), &self.made);
                if let Some((n, e)) = now.as_mut().and_then(|n| Some((tree.and_then(|t| at(t, &n.1))?, n))).map(|(e, n)| (n, e))
                    && let Some(new) = new
                {
                    if function == "_ReplaceNode" {
                        *e = new;
                    } else {
                        e.children.push(new);
                        n.1.push(e.children.len() - 1);
                    }
                    good = true;
                }
            }
            "_Parent" => {
                if let Some(n) = &mut now {
                    good = n.1.pop().is_some();
                    said = Some(name_of(tree, &n.1));
                }
            }
            "_FirstChildElement" => {
                let name = self.stack.pop().unwrap_or_default();
                if let Some(n) = &mut now
                    && let Some(e) = tree.and_then(|t| at(t, &n.1))
                    && let Some(k) = e.children.iter().position(|c| name.is_empty() || c.name == name)
                {
                    said = Some(e.children[k].name.clone());
                    n.1.push(k);
                    good = true;
                }
                said = Some(said.unwrap_or_default());
            }
            _ => eprintln!("installer: {function} is not known"),
        }
        self.stack.push(if good { "0" } else { "-1" }.into());
        self.stack.extend(said);
        self.now = now;
    }
}

/// A letter of Windows-1252.
fn letter(b: u8) -> char {
    match b {
        0x80..=0x9F => smr_data::HIGH[usize::from(b - 0x80)].unwrap_or(' '),
        b => char::from(b),
    }
}

/// A list mods can add to: the things in it, and what names them. Of some lists a thing counts as a whole.
struct Spec {
    list: &'static str,
    things: &'static [&'static str],
    name: &'static str,
    whole: bool,
}

fn spec(file: &str) -> Option<Spec> {
    const WHOLE: [(&str, &[&str], &str); 5] = [
        ("RRT_Effects.xml", &["EffectInfo"], "Type"),
        ("Names_ENU.xml", &["TextKey"], "Tag"),
        ("AudioDefines.xml", &["SoundData"], "SoundID"),
        ("Audio2DScripts.xml", &["Script2DSound"], "ScriptID"),
        ("Audio3DScripts.xml", &["Script3DSound"], "ScriptID"),
    ];
    let known = lists::LISTS.iter().map(|l| ((l.0, l.2, l.3), false)).chain(WHOLE.map(|l| (l, true)));
    let mut known = known.filter(|((list, things, _), _)| !things.is_empty() && list.eq_ignore_ascii_case(file));
    known.next().map(|((list, things, name), whole)| Spec { list, things, name, whole })
}

/// Do two elements say the same?
fn same(a: &XmlElement, b: &XmlElement) -> bool {
    a.name == b.name
        && a.text.trim() == b.text.trim()
        && a.children.len() == b.children.len()
        && a.children.iter().zip(&b.children).all(|(a, b)| same(a, b))
}

/// The things of a list that are new or changed, as a mod adds them; of one with fields of its own
/// only those that are.
fn additions(before: &XmlElement, after: &XmlElement, spec: &Spec) -> Vec<XmlElement> {
    let mut out = Vec::new();
    for thing in spec.things {
        let (mut old, mut new) = (Vec::new(), Vec::new());
        before.descendants(thing, &mut old);
        after.descendants(thing, &mut new);
        for t in new {
            let Some(called) = t.value(spec.name) else { continue };
            match old.iter().find(|o| o.value(spec.name).is_some_and(|v| v.eq_ignore_ascii_case(called))) {
                None => out.push(t.clone()),
                Some(o) if same(o, t) => {}
                Some(_) if spec.whole => out.push(t.clone()),
                Some(o) => {
                    let of = |e: &XmlElement, name: &str| e.children.iter().filter(|c| c.name == name).cloned().collect::<Vec<_>>();
                    let changed = |name: &str| {
                        let (a, b) = (of(o, name), of(t, name));
                        a.len() != b.len() || a.iter().zip(&b).any(|(a, b)| !same(a, b))
                    };
                    let children = t.children.iter().filter(|c| c.name == spec.name || changed(&c.name)).cloned().collect();
                    out.push(XmlElement { children, ..t.clone() });
                }
            }
        }
    }
    out
}

pub(crate) fn write_list(to: &Path, root: &str, things: &[XmlElement]) -> Result<()> {
    std::fs::create_dir_all(to.parent().context("a list without a folder")?)?;
    let all: String = things.iter().map(|t| lists::written(t) + "\n").collect();
    Ok(std::fs::write(to, format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{root}>\n{all}</{root}>\n"))?)
}

/// Every file under `dir`.
pub(crate) fn all_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        match e.file_type() {
            Ok(t) if t.is_dir() => all_files(&e.path(), out),
            Ok(t) if t.is_file() => out.push(e.path()),
            _ => {}
        }
    }
}

/// Lays out in `top` what the installer would.
fn lay_out(installer: &Path, game: &[PathBuf], top: &Path, done: &AtomicU32) -> Result<()> {
    let setup = Setup::open(installer)?;
    let mut script = Script::new(&setup, game)?;
    script.run()?;
    let mut wanted: BTreeMap<u32, Vec<PathBuf>> = BTreeMap::new();
    for (name, offset) in script.files.values() {
        if let Some(to) = target(top, name) {
            wanted.entry(*offset).or_default().push(to);
        }
    }
    if wanted.is_empty() {
        bail!("it holds no mod for this game");
    }
    setup.unpack(wanted.into_iter().collect(), done)?;
    // the lists it has changed, and those it brings whole
    for l in script.lists.values() {
        if let Some(to) = target(top, &l.path) {
            std::fs::create_dir_all(to.parent().context("a list without a folder")?)?;
            std::fs::write(&to, lists::written(&l.tree))?;
        }
    }
    let mut there = Vec::new();
    all_files(&top.join("CustomAssets"), &mut there);
    for path in there {
        // (those of a scenario stay with it)
        let common = !path.components().any(|c| c.as_os_str().eq_ignore_ascii_case("_SCENARIOS_"));
        let Some(spec) = path.file_name().and_then(|n| n.to_str()).filter(|_| common).and_then(spec) else { continue };
        let before = ["XML", "Localization", "XML/Audio"].iter().find_map(|d| of_game(game, &format!("Assets/{d}/{}", spec.list)));
        let Some((before, after)) = before.zip(list_in(&path)) else { continue };
        let new = additions(&before, &after, &spec);
        if !new.is_empty() {
            write_list(&top.join("Lists").join(spec.list), &before.name, &new)?;
        }
        std::fs::remove_file(&path)?;
    }
    // what it calls itself
    let name = script.text(-3_i32 as u32).trim().to_string();
    if !name.is_empty() && !top.join("about.txt").exists() {
        std::fs::write(top.join("about.txt"), name + "\n")?;
    }
    Ok(())
}

/// Where the unpacked mods are kept.
fn store() -> PathBuf {
    crate::maps::cache("Mods")
}

/// The folder an installer is unpacked to: of its own for each, also for another version of it.
fn folder(store: &Path, installer: &Path) -> Option<PathBuf> {
    let about = std::fs::metadata(installer).ok()?;
    let when = about.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(store.join(format!("{} {VERSION}-{:x}-{when:x}", installer.file_stem()?.to_str()?, about.len())))
}

/// The folder an installer has been unpacked to.
pub fn unpacked(installer: &Path) -> Option<PathBuf> {
    folder(&store(), installer).filter(|top| top.is_dir())
}

/// Takes away what was unpacked from installers that are no longer there.
fn forget(store: &Path, there: &[PathBuf]) {
    let used: Vec<PathBuf> = there.iter().filter_map(|p| folder(store, p)).collect();
    for old in std::fs::read_dir(store).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| !used.contains(p)) {
        let _ = std::fs::remove_dir_all(old);
    }
}

/// The installers in a folder with mods.
pub fn all(top: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: u32, out: &mut Vec<PathBuf>) {
        let mut inside: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
        inside.sort();
        for p in inside {
            if p.is_dir() {
                if depth > 0 && !files::is_mod(&p) {
                    walk(&p, depth - 1, out);
                }
            } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    walk(top, DEPTH, &mut out);
    out
}

/// Those that could not be unpacked since the program was started.
static FAILED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Unpacks an installer; `done` goes from 0 to 1000. The program itself is only read.
pub fn unpack(installer: &Path, install: &Path, done: &AtomicU32) -> Result<()> {
    let game: Vec<PathBuf> = files::patch(install).into_iter().chain([files::base(install)]).collect();
    let r = unpack_to(&store(), installer, &game, done);
    if r.is_err() {
        FAILED.lock().unwrap().push(installer.to_path_buf());
    }
    r
}

fn unpack_to(store: &Path, installer: &Path, game: &[PathBuf], done: &AtomicU32) -> Result<()> {
    let top = folder(store, installer).context("it cannot be read")?;
    let part = top.with_extension("part");
    for old in [&part, &top] {
        if old.exists() {
            std::fs::remove_dir_all(old).with_context(|| old.display().to_string())?;
        }
    }
    std::fs::create_dir_all(&part).with_context(|| part.display().to_string())?;
    let laid = lay_out(installer, game, &part, done).and_then(|_| Ok(std::fs::rename(&part, &top)?));
    if laid.is_err() {
        let _ = std::fs::remove_dir_all(&part);
    }
    laid
}

/// What is being unpacked in the background, and how far that is, from 0 to 1000.
static NOW: Mutex<Option<String>> = Mutex::new(None);
static DONE: AtomicU32 = AtomicU32::new(0);
static TROUBLE: Mutex<Vec<String>> = Mutex::new(Vec::new());
static ROUNDS: AtomicU32 = AtomicU32::new(0);

/// Begins to unpack what is still to be; true while that goes on.
pub fn begin(install: &Path) -> bool {
    let mut now = NOW.lock().unwrap();
    if now.is_some() {
        return true;
    }
    let there: Vec<PathBuf> = files::mod_folders().into_iter().flat_map(|top| all(&top)).collect();
    forget(&store(), &there);
    let failed = FAILED.lock().unwrap().clone();
    let all: Vec<PathBuf> = there.into_iter().filter(|p| !failed.contains(p) && unpacked(p).is_none()).collect();
    let name = |p: &Path| p.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
    *now = all.first().map(|p| name(p));
    if now.is_some() {
        DONE.store(0, Ordering::Relaxed);
        let install = install.to_path_buf();
        std::thread::spawn(move || {
            for p in all {
                *NOW.lock().unwrap() = Some(name(&p));
                let r = std::panic::catch_unwind(|| unpack(&p, &install, &DONE)).unwrap_or_else(|_| Err(anyhow::anyhow!("it is damaged")));
                if let Err(e) = r {
                    TROUBLE.lock().unwrap().push(format!("{} cannot be used: {e:#}.", name(&p)));
                }
            }
            *NOW.lock().unwrap() = None;
            ROUNDS.fetch_add(1, Ordering::Relaxed);
        });
    }
    now.is_some()
}

/// The installer that is being unpacked, and how much of it is done, from 0 to 1.
pub fn working() -> Option<(String, f32)> {
    let name = NOW.lock().unwrap().clone()?;
    Some((name, DONE.load(Ordering::Relaxed) as f32 / 1000.0))
}

/// Goes up whenever [`begin`] has come to its end.
pub fn rounds() -> u32 {
    ROUNDS.load(Ordering::Relaxed)
}

/// What went wrong since it was last asked for.
pub fn trouble() -> Vec<String> {
    std::mem::take(&mut *TROUBLE.lock().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRAINS: &str = "<RRTTrains><Train><szName>Old</szName><Power>5</Power><Cost>10</Cost></Train></RRTTrains>";

    /// A text of a script: `{21}` stands for a variable, `{doc}` for the player's documents.
    fn text(s: &str) -> Vec<u8> {
        let mut out = Vec::new();
        let mut rest = s;
        while let Some((before, after)) = rest.split_once('{') {
            out.extend(before.bytes());
            let (name, after) = after.split_once('}').unwrap();
            out.extend(name.parse::<u8>().map_or([254, 5, 46], |k| [253, 0x80 | k, 0x80]));
            rest = after;
        }
        out.extend(rest.bytes());
        out.push(0);
        out
    }

    /// The head and the files of an installer with one part, with these steps; a text of a step is a
    /// place in `texts`, the first being empty.
    fn parts(start: i32, steps: &[[u32; 7]], texts: &[&str], files: &[&[u8]]) -> (Vec<u8>, Vec<u8>, Vec<u32>) {
        let (mut table, mut places) = (Vec::new(), Vec::new());
        for t in texts {
            places.push(table.len() as u32);
            table.extend(text(t));
        }
        let mut data = Vec::new();
        for f in files {
            data.extend((f.len() as u32).to_le_bytes());
            data.extend(*f);
        }
        let row = 24;
        let sections = START as u32 + 4;
        let at = [0, sections, sections + row, sections + row + 28 * steps.len() as u32];
        let languages = at[3] + table.len() as u32;
        let mut head: Vec<u8> = Vec::new();
        let mut put = |n: u32| head.extend(n.to_le_bytes());
        put(0);
        for (at, n) in [(0, 0), (at[1], 1), (at[2], steps.len() as u32), (at[3], 0), (languages, 1), (0, 0), (0, 0), (0, 0)] {
            put(at);
            put(n);
        }
        (17..START / 4).for_each(|_| put(0));
        put(start as u32);
        for n in [0, 0, 1, 0, steps.len() as u32, 0] {
            put(n);
        }
        steps.iter().flatten().for_each(|&n| put(n));
        head.extend(table);
        head.extend([0; 10]);
        for t in [0, 0, *places.last().unwrap()] {
            head.extend(t.to_le_bytes());
        }
        (head, data, places)
    }

    fn installer(head: &[u8], data: &[u8], solid: bool) -> Vec<u8> {
        let mut out = vec![b'M'; 1024];
        out.extend([0, 0, 0, 0, 0xEF, 0xBE, 0xAD, 0xDE]);
        out.extend(b"NullsoftInst");
        out.extend((head.len() as u32).to_le_bytes());
        let body = [&(head.len() as u32).to_le_bytes(), head, data].concat();
        out.extend((body.len() as u32).to_le_bytes());
        if solid {
            let options = lzma_rust2::LzmaOptions::with_preset(1);
            let mut w = lzma_rust2::LzmaWriter::new_no_header(Vec::new(), &options, true).unwrap();
            w.write_all(&body).unwrap();
            let packed = w.finish().unwrap();
            out.push(options.get_props());
            out.extend(options.dict_size.to_le_bytes());
            out.extend(packed);
        } else {
            out.extend(body);
        }
        out
    }

    struct Dir(PathBuf);

    impl Dir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("smr-installer-{}-{name}", std::process::id()));
            std::fs::create_dir_all(dir.join("game/Assets/XML")).unwrap();
            std::fs::write(dir.join("game/Assets/XML/RRT_Trains.xml"), TRAINS).unwrap();
            Self(dir)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Lays out a model, a new engine, and what the game's own engine is given.
    fn script() -> (Vec<u8>, Vec<u8>) {
        const DLL: &str = "{26}\\XML.dll";
        let texts = [
            "",
            "{21}\\CustomAssets\\XML\\",
            "Engine.nif",
            "Software\\Firaxis Games\\Sid Meier's Railroads!",
            "INSTALLDIR",
            "{0}\\Assets\\XML\\RRT_Trains.xml",
            "{21}\\CustomAssets\\XML\\RRT_Trains.xml",
            DLL,
            "_LoadFile",
            "_XPathNode",
            "_CreateNode",
            "_InsertEndChild",
            "_Parent",
            "_FirstChildElement",
            "_ReplaceNode",
            "//RRTTrains",
            "<Train><szName>New & Fast</szName><Power>9</Power></Train>",
            "{2}",
            "//RRTTrains/Train/szName[text()='Old']",
            "<Power>7</Power>",
            "Power",
            "0",
            "{doc}\\My Games\\Sid Meier's Railroads!\\UserMaps\\..\\..\\Out.nif",
            "{25}\\Elsewhere.nif",
            "Run.exe",
            "{0}\\Resource\\Icon.tga",
            "Two Engines 1.0",
        ];
        let at = |t: &str| parts(-1, &[], &texts, &[]).2[texts.iter().position(|x| *x == t).unwrap()];
        let push = |t: &str| [31, at(t), 0, 0, 0, 0, 0];
        let pop = |v: u32| [31, v, 1, 0, 0, 0, 0];
        let call = |f: &str| [44, at(DLL), at(f), 0, 0, 0, 0];
        let file = |t: &str, k: u32| [20, 0, at(t), k, 0, 0, 0];
        let steps = [
            [11, at("{21}\\CustomAssets\\XML\\"), 1, 0, 0, 0, 0],
            file("Engine.nif", 0),
            file("Run.exe", 0),
            file(texts[22], 9),
            file(texts[23], 9),
            // the list is not there yet: it comes from the game
            [12, at(texts[6]), 8, 0, 0, 0, 0],
            file("{0}\\Resource\\Icon.tga", 9),
            [46, at(texts[5]), at("{21}\\CustomAssets\\XML\\"), 0, 0, 0, 0],
            push(texts[6]),
            call("_LoadFile"),
            pop(1),
            push("//RRTTrains"),
            call("_XPathNode"),
            pop(1),
            push(texts[16]),
            call("_CreateNode"),
            pop(2),
            push("{2}"),
            call("_InsertEndChild"),
            pop(1),
            push(texts[18]),
            call("_XPathNode"),
            pop(1),
            // (what is not found is not changed)
            [26, at("{2}"), at("0"), 33, 0, 0, 0],
            call("_Parent"),
            pop(1),
            pop(1),
            push(texts[19]),
            call("_CreateNode"),
            pop(2),
            push("Power"),
            call("_FirstChildElement"),
            push("{2}"),
            call("_ReplaceNode"),
            [1, 0, 0, 0, 0, 0, 0],
            // the start
            [52, 0, 0x8000_0002, at(texts[3]), at("INSTALLDIR"), 0, 0],
            [3, 0, 0, 0, 0, 0, 0],
        ];
        let start = steps.iter().position(|s| s[0] == 52).unwrap();
        let (head, data, _) = parts(start as i32, &steps, &texts, &[b"model", b"stray"]);
        (head, data)
    }

    #[test]
    fn an_installer_becomes_a_mod_without_being_run() {
        let (head, data) = script();
        for solid in [false, true] {
            let dir = Dir::new(if solid { "solid" } else { "plain" });
            let exe = dir.0.join("Setup.exe");
            std::fs::write(&exe, installer(&head, &data, solid)).unwrap();
            unpack_to(&dir.0.join("store"), &exe, &[dir.0.join("game")], &AtomicU32::new(0)).unwrap();
            let top = folder(&dir.0.join("store"), &exe).unwrap();
            let read = |p: &str| std::fs::read_to_string(top.join(p)).unwrap();
            assert_eq!(read("CustomAssets/XML/Engine.nif"), "model");
            assert_eq!(read("about.txt"), "Two Engines 1.0\n");
            let mut all = Vec::new();
            all_files(&dir.0.join("store"), &mut all);
            assert_eq!(read("Resource/Icon.tga"), "stray");
            assert_eq!(all.len(), 4, "{all:?}");
            let list = read("Lists/RRT_Trains.xml");
            let own = "<Train><szName>Old</szName><Power>7</Power></Train>";
            assert!(list.contains("<szName>New &amp; Fast</szName>") && list.contains(own) && !list.contains("Cost"), "{list}");
            // it stays as long as its installer is there
            forget(&dir.0.join("store"), &[exe]);
            assert!(top.is_dir());
            forget(&dir.0.join("store"), &[]);
            assert!(!top.exists());
        }
    }

    #[test]
    fn what_is_no_installer_of_a_mod_says_so() {
        let dir = Dir::new("bad");
        let (head, data) = script();
        let whole = installer(&head, &data, true);
        let why = |bytes: &[u8]| {
            let exe = dir.0.join("Bad.exe");
            std::fs::write(&exe, bytes).unwrap();
            let r = unpack_to(&dir.0.join("store"), &exe, &[dir.0.join("game")], &AtomicU32::new(0));
            assert_eq!(std::fs::read_dir(dir.0.join("store")).unwrap().count(), 0);
            format!("{:#}", r.unwrap_err())
        };
        assert_eq!(why(&[b'M'; 4096]), "it is not an installer this game can read");
        let (empty, none, _) = parts(-1, &[[1, 0, 0, 0, 0, 0, 0]], &["", "Nothing"], &[]);
        assert_eq!(why(&installer(&empty, &none, false)), "it holds no mod for this game");
        let (endless, none, _) = parts(-1, &[[2, 1, 0, 0, 0, 0, 0]], &["", "Nothing"], &[]);
        assert_eq!(why(&installer(&endless, &none, false)), "its script never ends");
        for cut in [1_060, 1_200, whole.len() / 2] {
            why(&whole[..cut]);
        }
    }
}
