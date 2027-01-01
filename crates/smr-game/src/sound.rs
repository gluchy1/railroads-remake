//! Sounds of the original (Assets/XML/Audio): a script (AS2D_*: as it is, AS3D_*: from a place of
//! the map) names a sound (SND_*, AudioDefines.xml) whose file is `<Filename>.wav` or one of its
//! numbered variants `<Filename>-NNN.wav` (Audio FPKs, Assets/Sounds). They are as loud as the
//! original's library makes them (Miles 7.0).

use macroquad::math::{Vec3, vec3};
use macroquad::rand::gen_range;
use quad_snd::voice::{self, Clip, Tone, Voice};
use smr_game::anim::Sequence;
use smr_game::assets::Assets;
use smr_game::cues::Start;
use smr_game::files::Folder;
use smr_game::game::Game;
use smr_game::world::World;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

/// Scripts the game plays, read as it starts.
pub const SCRIPTS: [&str; 27] = [
    "AS2D_LAYANNEX",
    "AS2D_CLANG",
    "AS2D_ROUNDHOUSE",
    "AS2D_ROUNDHOUSE_SELECT",
    "AS2D_TURNTABLE",
    "AS2D_AUCTION_TICK",
    "AS2D_AUCTION_TIME_RUNNING_OUT",
    "AS2D_NEWSPAPER_MISSION_OFFERED",
    "AS2D_NEWSPAPER_MISSION_COMPLETED",
    "AS2D_NEWSPAPER_SCENARIO_GOAL_COMPLETED",
    "AS2D_NEWSPAPER_BUYOUT_GOOD",
    "AS2D_NEWSPAPER_BUYOUT_BAD",
    "AS2D_RETIRE_GOOD",
    "AS2D_RETIRE_MEDIOCRE",
    "AS2D_RETIRE_BAD",
    "AS2D_BUTTONCLICK",
    "AS2D_LAYTRACK",
    "AS2D_LAYDEPOT",
    "AS2D_NEWSPAPER_RANDOM_GOOD",
    "AS2D_NEWSPAPER_RANDOM_BAD",
    "AS2D_NEWSPAPER_SPEED_RECORD",
    "AS2D_CASH",
    "AS2D_AUCTION_BID",
    "AS2D_AUCTION_GAVEL_START",
    "AS2D_AUCTION_GAVEL_END",
    "AS2D_ERROR",
    "AS2D_SMALLCLINK",
];

/// Kinds of sounds, each with a volume of its own in the options (`SoundType` of a script).
pub const SFX: usize = 0;
pub const MUSIC: usize = 1;
pub const INTERFACE: usize = 2;
pub const AMBIENCE: usize = 3;

/// What a script says; of each pair every play rolls a value between the two.
#[derive(Clone, Debug, Default)]
pub struct Rule {
    /// File without its ending.
    file: String,
    kind: usize,
    /// 0..1.
    volume: [f32; 2],
    /// Added to the recording's own rate, in Hz.
    pitch: [f32; 2],
    /// Full volume up to here, silent from there.
    near: [f32; 2],
    far: [f32; 2],
    /// How much of it echoes.
    wet: [f32; 2],
    looped: bool,
}

/// A list of sounds with those of the mods and of a player's map laid over it, which stand for it in
/// the original: most of them were made from older ones and lack some sounds.
fn list(install: &Path, name: &str) -> String {
    smr_game::lists::layers(install, &format!("Assets/XML/Audio/{name}"))
        .into_iter()
        .filter_map(|p| std::fs::read_to_string(p).ok())
        .collect()
}

/// Every sound script by its name.
fn rules(install: &Path) -> HashMap<String, Rule> {
    let read = |name: &str| list(install, name);
    let defines = read("AudioDefines.xml");
    let files: HashMap<&str, &str> = values(&defines, "SoundData", "SoundID", "Filename").into_iter().collect();
    let mut all = HashMap::new();
    for (xml, block) in [("Audio2DScripts.xml", "Script2DSound"), ("Audio3DScripts.xml", "Script3DSound")] {
        for part in read(xml).split(&format!("<{block}>")).skip(1) {
            let pair = |low: &str, high: &str| [low, high].map(|tag| field(part, tag).parse::<f32>().unwrap_or(0.0));
            let kind = match field(part, "SoundType") {
                "GAME_MUSIC" => MUSIC,
                "GAME_INTERFACE" => INTERFACE,
                "GAME_AMBIENCE" => AMBIENCE,
                _ => SFX,
            };
            let rule = Rule {
                file: files.get(field(part, "SoundID")).unwrap_or(&"").to_string(),
                kind,
                volume: pair("iMinVolume", "iMaxVolume").map(|v| v / 100.0),
                pitch: pair("iPitchChangeDown", "iPitchChangeUp"),
                near: pair("iMinDistanceForMaxVolume", "iMaxDistanceForMaxVolume"),
                far: pair("iMinCutoffDistance", "iMaxCutoffDistance"),
                wet: pair("fMinWetLevel", "fMaxWetLevel"),
                looped: field(part, "bLooping") == "1",
            };
            all.insert(field(part, "ScriptID").to_string(), rule);
        }
    }
    all
}

fn field<'a>(block: &'a str, tag: &str) -> &'a str {
    let (open, close) = (format!("<{tag}>"), format!("</{tag}>"));
    block.split_once(open.as_str()).and_then(|(_, r)| r.split_once(close.as_str())).map_or("", |(v, _)| v.trim())
}

fn values<'a>(xml: &'a str, block: &str, a: &str, b: &str) -> Vec<(&'a str, &'a str)> {
    xml.split(&format!("<{block}>")).skip(1).map(|s| (field(s, a), field(s, b))).collect()
}

fn roll([a, b]: [f32; 2]) -> f32 {
    if a < b { gen_range(a, b) } else { a }
}

/// Loudness of a volume of 0..1 on each side: its power of 5/3, times 0.5^0.3 for a sound in the
/// middle (of Mss32.dll).
fn loud(volume: f32) -> f32 {
    volume.max(0.0).powf(5.0 / 3.0) * MIDDLE
}

const MIDDLE: f32 = 0.812_252_4;

/// What the echo takes of a sound: the original sets its library to a forest, whose
/// echo has 0.111 of what goes in, not less for standing in the middle.
const ECHO: f32 = 0.111 / MIDDLE;

/// How fast a recording runs with `shift` Hz added to its rate.
fn speed(clip: &Clip, shift: f32) -> f32 {
    (1.0 + shift / clip.rate()).max(0.05)
}

/// Nothing to hear, nothing moving on.
const HELD: Tone = Tone { sides: [0.0; 2], speed: 0.0, echo: 0.0 };

/// Where the player listens from: the spot looked at, the lower the farther the camera is
/// (`fListenerDistance` when it is as far as it gets), and with
/// the top of the head the way the camera looks: the original faces it up.
#[derive(Clone, Copy)]
pub struct Ears {
    pub at: Vec3,
    right: Vec3,
    /// Volumes of the kinds of sounds (options).
    pub gains: [f32; 4],
    /// Time stands still.
    pub held: bool,
}

impl Ears {
    pub fn new(eye: Vec3, target: Vec3, gains: [f32; 4], held: bool) -> Self {
        let look = target - eye;
        let ahead = vec3(look.x, look.y, 0.0).normalize_or_zero();
        Self { at: target - Vec3::Z * look.length() * (1000.0 / 8250.0), right: ahead.cross(Vec3::Z), gains, held }
    }

    /// How much there is here of a sound at `from`: all up to `near`, then by the inverse of the
    /// distance, nothing from `far` on.
    fn reach(&self, from: Vec3, near: f32, far: f32) -> f32 {
        let (d, near) = (from.distance(self.at), near.max(1.0));
        if d >= far { 0.0 } else { near / d.max(near) }
    }

    /// What the game itself takes off the volume of a sound at `from`, besides what [`Self::reach`]
    /// leaves of it: from nothing at `near` to all at `far`, by the squares of the distances.
    fn lost(&self, from: Vec3, near: f32, far: f32) -> f32 {
        let [d, near, far] = [from.distance(self.at), near, far].map(|x| x * x);
        if far > near { ((d - near) / (far - near)).max(0.0) } else { 0.0 }
    }

    /// Shares of the left and the right speaker in a sound at `from`.
    fn sides(&self, from: Vec3) -> [f32; 2] {
        let way = from - self.at;
        let far = way.length();
        if far < 1e-3 { [std::f32::consts::FRAC_1_SQRT_2; 2] } else { spread(way.dot(self.right) / far, way.z / far) }
    }
}

/// Shares of the left and the right speaker in a sound from so far to the right and so far up: the
/// listener faces up, so the speakers stand 45° to either side of that, and of what one right below
/// would get each takes a sixth.
fn spread(right: f32, up: f32) -> [f32; 2] {
    const S: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let turned = [(up - right) * S, (up + right) * S, -up].map(|s| std::f32::consts::PI - s.clamp(-1.0, 1.0).acos());
    let all: f32 = turned.iter().sum();
    let [left, right, behind] = turned.map(|a| (a / all).sqrt());
    [left, right].map(|s| (s + behind / 6.0).min(1.0))
}

/// A sound now heard from a place of the map.
pub struct Playing {
    voice: Voice,
    pub clip: Clip,
    kind: usize,
    /// Hz added to the recording's rate.
    pub shift: f32,
    volume: f32,
    /// For a sound of an ambience: how loud that is.
    within: Option<f32>,
    /// Played in the middle, as loud as the game wants it wherever it is, and without an echo.
    middle: bool,
    near: f32,
    far: f32,
    wet: f32,
    pub at: Vec3,
    /// 0..1 and its change in a second.
    fade: f32,
    change: f32,
    /// Seconds of the recording gone by.
    pub age: f32,
    looped: bool,
    /// Died away it stands where it has got to, and is not over.
    rests: bool,
    sent: Tone,
}

impl Playing {
    pub fn start(sfx: &Sfx, script: &str, at: Vec3, fade_in: f32) -> Option<Self> {
        let (rule, clips) = sfx.scripts.get(script)?;
        Some(Self::of(rule, clips[gen_range(0, clips.len())].clone(), at, fade_in))
    }

    /// The same, heard through once. The lists have many a sound go round that comes only now and then,
    /// with a pause after it (a horn in the street): it is started anew each time.
    pub fn once(sfx: &Sfx, script: &str, at: Vec3) -> Option<Self> {
        let (rule, clips) = sfx.scripts.get(script)?;
        Some(Self::through(rule, clips[gen_range(0, clips.len())].clone(), at))
    }

    fn through(rule: &Rule, clip: Clip, at: Vec3) -> Self {
        Self::of(&Rule { looped: false, ..rule.clone() }, clip, at, 0.0)
    }

    fn of(rule: &Rule, clip: Clip, at: Vec3, fade_in: f32) -> Self {
        Self {
            // it comes up to its loudness within the first buffer, so no sound begins with a click
            voice: voice::play(&clip, rule.looped, HELD),
            clip,
            kind: rule.kind,
            shift: roll(rule.pitch),
            volume: roll(rule.volume),
            within: None,
            middle: false,
            near: roll(rule.near),
            far: roll(rule.far),
            wet: roll(rule.wet),
            at,
            fade: if fade_in > 0.0 { 0.0 } else { 1.0 },
            change: if fade_in > 0.0 { 1.0 / fade_in } else { 0.0 },
            age: 0.0,
            looped: rule.looped,
            rests: false,
            sent: HELD,
        }
    }

    /// As a part of an ambience as loud as `k`.
    fn within(self, k: f32) -> Self {
        Self { within: Some(k), ..self }
    }

    /// How loud it is with `lost` of its volume gone on the way. The sounds of an ambience count their
    /// own volume twice.
    fn level(&self, lost: f32, muffle: f32) -> f32 {
        match self.within {
            Some(k) => (self.volume - lost).max(0.0) * self.volume * k * self.fade,
            None => (self.volume * self.fade * muffle - lost).max(0.0),
        }
    }

    pub fn over(&self) -> bool {
        (!self.looped && self.age >= self.clip.secs()) || (self.change < 0.0 && self.fade <= 0.0 && !self.rests)
    }

    pub fn stop(self) {
        self.voice.stop();
    }

    /// From now on it goes to `to` of its loudness in `secs`, however loud it is.
    fn fades(&mut self, to: f32, secs: f32) {
        self.change = if to > 0.0 { (to - self.fade) / secs } else { -self.fade.max(1e-3) / secs };
    }

    /// Dies away in `secs`, or stops.
    pub fn leave(mut self, secs: f32, loose: &mut Vec<Playing>) {
        if secs <= 0.0 {
            self.stop();
        } else {
            self.fades(0.0, secs);
            loose.push(self);
        }
    }

    /// The original starts the sounds of an ambience that come again without their place.
    fn in_the_middle(mut self) -> Self {
        self.middle = true;
        self
    }

    /// Silent and still until the next [`Self::tick`].
    pub fn hold(&mut self) {
        self.send(HELD);
    }

    /// Once a frame; `muffle`: how much of it gets out of a tunnel.
    pub fn tick(&mut self, ears: &Ears, dt: f32, muffle: f32) {
        if ears.held || (self.rests && self.fade <= 0.0 && self.change <= 0.0) {
            return self.hold();
        }
        let speed = speed(&self.clip, self.shift);
        self.fade = (self.fade + self.change * dt).clamp(0.0, 1.0);
        self.age += dt * speed;
        let k = loud(self.level(ears.lost(self.at, self.near, self.far), muffle) * ears.gains[self.kind]);
        if self.middle {
            return self.send(Tone { sides: [k; 2], speed, echo: 0.0 });
        }
        let k = k * ears.reach(self.at, self.near, self.far);
        self.send(Tone { sides: ears.sides(self.at).map(|s| s * k), speed, echo: k * self.wet * ECHO });
    }

    fn send(&mut self, tone: Tone) {
        let differs = |a: f32, b: f32| (a - b).abs() > 0.002 || (a == 0.0) != (b == 0.0);
        if differs(tone.speed, self.sent.speed) || differs(tone.sides[0], self.sent.sides[0]) || differs(tone.sides[1], self.sent.sides[1])
        {
            self.voice.set(tone);
            self.sent = tone;
        }
    }
}

/// Moves sounds left to themselves on and lets go of those that are over.
pub fn tick_loose(loose: &mut Vec<Playing>, ears: &Ears, dt: f32) {
    for k in (0..loose.len()).rev() {
        loose[k].tick(ears, dt, 1.0);
        if loose[k].over() {
            loose.swap_remove(k).stop();
        }
    }
}

/// Scripts with their recordings, ready to be played.
pub struct Sfx {
    /// Script → what it says, and its recordings.
    scripts: HashMap<String, (Rule, Vec<Clip>)>,
    /// Volumes of the kinds of sounds (options).
    pub gains: [f32; 4],
    /// The music [`Self::screen_music`] plays, and how loud.
    screen: Option<(&'static str, Voice, f32)>,
}

/// IMA ADPCM WAV (`fmt ` tag 0x11; Error.wav and others in the Audio FPKs): per block a 4-byte
/// header per channel (predictor, step index), then nibbles low first, interleaved 4 bytes per
/// channel.
fn ima_adpcm(b: &[u8]) -> Option<Clip> {
    const STEPS: [i32; 89] = [
        7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143,
        157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552,
        1707, 1878, 2066, 2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487,
        12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
    ];
    const INDEX: [i32; 16] = [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8];
    let u16at = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let u32at = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let (mut at, mut fmt, mut data) = (12, None, None);
    while at + 8 <= b.len() {
        let len = u32at(at + 4);
        match &b[at..at + 4] {
            b"fmt " if at + 24 <= b.len() => fmt = Some(at + 8),
            b"data" => data = Some((at + 8, len.min(b.len() - at - 8))),
            _ => {}
        }
        at += 8 + len + (len & 1);
    }
    let (f, (d0, dlen)) = (fmt?, data?);
    if u16at(f) != 0x11 || u16at(f + 14) != 4 {
        return None;
    }
    let ch = u16at(f + 2) as usize;
    let rate = u32at(f + 4) as u32;
    let align = u16at(f + 12) as usize;
    if !(1..=2).contains(&ch) || align < 4 * ch {
        return None;
    }
    let mut out: Vec<i16> = Vec::new();
    for block in b[d0..d0 + dlen].chunks(align) {
        if block.len() < 4 * ch {
            break;
        }
        let mut pred = [0i32; 2];
        let mut idx = [0i32; 2];
        for c in 0..ch {
            pred[c] = i16::from_le_bytes([block[4 * c], block[4 * c + 1]]) as i32;
            idx[c] = (block[4 * c + 2] as i32).clamp(0, 88);
        }
        let body = &block[4 * ch..];
        let mut chans: Vec<Vec<i16>> = (0..ch).map(|c| vec![pred[c] as i16]).collect();
        for (k, word) in body.chunks(4).enumerate() {
            let c = k % ch;
            for &byte in word {
                for nib in [byte & 15, byte >> 4] {
                    let step = STEPS[idx[c] as usize];
                    let mut diff = step >> 3;
                    if nib & 4 != 0 {
                        diff += step;
                    }
                    if nib & 2 != 0 {
                        diff += step >> 1;
                    }
                    if nib & 1 != 0 {
                        diff += step >> 2;
                    }
                    pred[c] = if nib & 8 != 0 { pred[c] - diff } else { pred[c] + diff }.clamp(-32768, 32767);
                    idx[c] = (idx[c] + INDEX[nib as usize]).clamp(0, 88);
                    chans[c].push(pred[c] as i16);
                }
            }
        }
        let n = chans.iter().map(Vec::len).min().unwrap_or(0);
        for i in 0..n {
            for c in &chans {
                out.push(c[i]);
            }
        }
    }
    Clip::new(out, ch, rate)
}

/// Scripts named in the text keys of the animations: machines, bells, whistles.
fn said(assets: &Assets) -> Vec<String> {
    let speaks = |kf: &&str| assets.read(kf).is_ok_and(|b| b.windows(6).any(|w| w.eq_ignore_ascii_case(b"SOUND:")));
    let starts = |kf: &str| Sequence::load(assets, kf).map(|s| s.cues).unwrap_or_default().into_iter().flat_map(|c| c.starts);
    let script = |s: Start| if let Start::Sound(s) = s { Some(s.to_string()) } else { None };
    assets.names_with(".kf").into_iter().filter(speaks).flat_map(starts).filter_map(script).collect()
}

/// Recordings of `file`: `-000`, `-001` and so on up to the first missing, or else the one without a
/// number.
fn variants(assets: &Assets, file: &str) -> Vec<String> {
    let base = file.to_lowercase();
    let mut all: Vec<String> = (0..1000).map(|n| format!("{base}-{n:03}.wav")).take_while(|w| assets.contains(w)).collect();
    if all.is_empty() && !base.is_empty() {
        all.extend(Some(format!("{base}.wav")).filter(|w| assets.contains(w)));
    }
    all
}

impl Sfx {
    /// The scripts of that name, those the animations name and every conductor's shout, read and
    /// decoded over several threads.
    pub fn load(install: &Path, mut names: Vec<String>) -> Self {
        let mut rules = rules(install);
        let mut scripts = HashMap::new();
        let assets = Assets::open(install);
        if let Ok(assets) = &assets {
            // (some animations of beasts name sounds of another game)
            names.extend(said(assets).into_iter().filter(|s| rules.contains_key(s)));
        }
        names.extend(rules.keys().filter(|s| s.starts_with("AS3D_ALL_ABOARD")).cloned());
        names.sort();
        names.dedup();
        if let Ok(assets) = assets {
            let clip = |bytes: Vec<u8>| Clip::wav(&bytes).or_else(|| ima_adpcm(&bytes));
            let files = |name: &str| -> Vec<Clip> {
                let list: Vec<Clip> = variants(&assets, name).iter().filter_map(|w| clip(assets.read(w).ok()?)).collect();
                if !list.is_empty() || name.is_empty() {
                    return list;
                }
                // loose files in Assets/Sounds (WAV, or MP3 decoded here)
                ["UI", "WrapperMusic", "Ambient"]
                    .iter()
                    .find_map(|dir| {
                        let d = Folder::new(install, &format!("Assets/Sounds/{dir}"));
                        let wav = std::fs::read(d.join(format!("{name}.wav"))).ok().and_then(clip);
                        wav.or_else(|| decode_mp3(&d.join(format!("{name}.mp3"))))
                    })
                    .into_iter()
                    .collect()
            };
            // several scripts may name one file
            let mut wanted: Vec<&str> = names.iter().filter_map(|n| Some(rules.get(n)?.file.as_str())).collect();
            wanted.sort_unstable();
            wanted.dedup();
            let next = std::sync::atomic::AtomicUsize::new(0);
            let found = Mutex::new(HashMap::new());
            std::thread::scope(|t| {
                for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()).min(8) {
                    t.spawn(|| {
                        while let Some(file) = wanted.get(next.fetch_add(1, Ordering::Relaxed)) {
                            let clips = files(file);
                            found.lock().unwrap().insert(file.to_string(), clips);
                        }
                    });
                }
            });
            let found = found.into_inner().unwrap();
            for name in &names {
                if let Some(rule) = rules.remove(name)
                    && let Some(clips) = found.get(&rule.file).filter(|c| !c.is_empty())
                {
                    scripts.insert(name.clone(), (rule, clips.clone()));
                }
            }
        }
        for s in names.iter().filter(|s| !scripts.contains_key(*s)) {
            eprintln!("sound missing: {s}");
        }
        eprintln!("sounds: {} of {} scripts loaded", scripts.len(), names.len());
        Self { scripts, gains: [1.0; 4], screen: None }
    }

    /// Whether a script has its recordings.
    #[cfg(test)]
    pub fn has(&self, script: &str) -> bool {
        self.scripts.contains_key(script)
    }

    /// Plays a script as it is.
    pub fn play(&self, script: &str) {
        let Some((rule, clips)) = self.scripts.get(script) else { return };
        let clip = &clips[gen_range(0, clips.len())];
        let k = loud(roll(rule.volume) * self.gains[rule.kind]);
        if k > 0.0 {
            voice::play(clip, false, Tone { sides: [k; 2], speed: speed(clip, roll(rule.pitch)), echo: 0.0 });
        }
    }

    /// Music of a screen of its own (roundhouse, new engine, the end): once a frame, it goes round
    /// until there is none or another one. `held`: silent and still.
    pub fn screen_music(&mut self, script: Option<&'static str>, held: bool) {
        if self.screen.as_ref().map(|s| s.0) != script {
            if let Some((_, voice, _)) = self.screen.take() {
                voice.stop();
            }
            self.screen = script.and_then(|s| Some((s, voice::play(&self.scripts.get(s)?.1[0], true, HELD), 0.0)));
        }
        if let Some((script, voice, sent)) = &mut self.screen {
            let rule = &self.scripts[*script].0;
            let k = if held { 0.0 } else { loud(rule.volume[1] * self.gains[rule.kind]) };
            if k != *sent {
                voice.set(Tone { sides: [k; 2], speed: if held { 0.0 } else { 1.0 }, echo: 0.0 });
                *sent = k;
            }
        }
    }
}

/// How near a city must be for its music (`fCityVolumeFalloffDistance`).
pub const CITY_REACH: f32 = 3000.0;
/// Seconds an old ambience takes to die away; the new one comes up in half of it. It
/// begins at once: `iSoundscapeTimer`, which should make it wait, is set as already over.
const SCAPE_FADE: f32 = 1.0;

/// How loud all sounds of an ambience are, drawn as it begins, and its 3D scripts.
struct Scape {
    volume: [f32; 2],
    scripts: Vec<String>,
}

/// The sounds of the place looked at (AudioSoundscapeScripts.xml; chosen): the
/// nearest city or industry within 2000 of the listener, by age and size of the city, else the
/// ground under it.
pub struct Ambience {
    scapes: HashMap<String, Scape>,
    /// Of the one heard now.
    volume: f32,
    /// 3D script → shortest and longest pause between two plays; none = it goes on.
    pauses: HashMap<String, (f64, f64)>,
    /// 3D script → how far to the north of the listener it sounds (a bird); none = where
    /// the ambience comes from.
    ahead: HashMap<String, (f32, f32)>,
    /// Industry type name → its soundscape.
    industries: HashMap<String, String>,
    now: Option<(String, Option<[f32; 3]>)>,
    /// Scripts that go on or are heard once, and those that come now and then.
    loops: Vec<Playing>,
    others: Vec<(String, Turn)>,
    /// Sounds left to themselves.
    loose: Vec<Playing>,
}

/// A sound that comes now and then.
enum Turn {
    /// Starts at this time.
    Waits(f64),
    Plays(Playing),
}

impl Ambience {
    pub fn new(install: &Path) -> Self {
        let scapes: HashMap<String, Scape> = list(install, "AudioSoundscapeScripts.xml")
            .split("<ScriptSoundscape>")
            .skip(1)
            .filter_map(|b| {
                let mut ids = b.split("<ScriptID>").skip(1).filter_map(|s| Some(s.split_once("</")?.0.trim().to_string()));
                let volume = ["iMinVolume", "iMaxVolume"].map(|tag| field(b, tag).parse::<f32>().map_or(1.0, |v| v / 100.0));
                Some((ids.next()?, Scape { volume, scripts: ids.collect() }))
            })
            .collect();
        let scripts = list(install, "Audio3DScripts.xml");
        let long: HashMap<&str, &str> = values(&scripts, "Script3DSound", "ScriptID", "iMaxTimeDelay").into_iter().collect();
        let pauses = values(&scripts, "Script3DSound", "ScriptID", "iMinTimeDelay")
            .into_iter()
            .filter_map(|(id, a)| {
                let (a, b): (f64, f64) = (a.parse().ok()?, long.get(id)?.parse().ok()?);
                (b > 0.0).then(|| (id.to_string(), (a / 1000.0, b / 1000.0)))
            })
            .collect();
        let most: HashMap<&str, &str> = values(&scripts, "Script3DSound", "ScriptID", "iMaxDistanceFromListener").into_iter().collect();
        let ahead = values(&scripts, "Script3DSound", "ScriptID", "iMinDistanceFromListener")
            .into_iter()
            .filter_map(|(id, a)| Some((id.to_string(), (a.parse().ok()?, most.get(id)?.parse().ok()?))))
            .filter(|(_, (_, b))| *b > 0.0)
            .collect();
        let mut industries = HashMap::new();
        if let Ok(list) = smr_game::lists::tree(install, "RRT_Industries.xml") {
            let mut all = Vec::new();
            list.descendants("RRTIndustry", &mut all);
            industries
                .extend(all.iter().filter_map(|i| {
                    Some((i.value("szName")?.to_string(), i.value("szSoundScape").filter(|s| !s.is_empty())?.to_string()))
                }));
        }
        Self { scapes, volume: 1.0, pauses, ahead, industries, now: None, loops: Vec::new(), others: Vec::new(), loose: Vec::new() }
    }

    /// Every 3D script an ambience may play.
    pub fn scripts(&self) -> impl Iterator<Item = String> + '_ {
        self.scapes.values().flat_map(|s| &s.scripts).cloned()
    }

    /// What is heard at `ear`, and where it comes from (none: all around); `sizes` are half those of
    /// the cities.
    fn choose(&self, game: &Game, ear: [f32; 3], sizes: &[f32]) -> (String, Option<[f32; 3]>) {
        let cities = game.world.cities.len();
        let flat = |p: [f32; 3]| (p[0] - ear[0]).hypot(p[1] - ear[1]);
        let near = (0..game.producers.len()).map(|q| (game.away_from(q, ear, sizes.get(q).copied().unwrap_or(0.0)), q));
        let near = near.min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((k, p)) = near.map(|(_, k)| (k, game.seen_at(k))) {
            // 2000, by a table of roots that rounds down
            if flat(p).powi(2) + (p[2] - ear[2]).powi(2) < 4_014_080.0 {
                let scape = if k < cities {
                    let age = ["EARLY", "MIDDLE", "LATE"][game.world.age(game.calendar.year).min(2)];
                    Some(format!("ASSS_CITY_{age}_{}_AMB", if game.producers[k].level < 2 { "SMALL" } else { "LARGE" }))
                } else {
                    let ty = game.world.industries.get(k - cities).map(|i| &game.world.industry_types[i.ty].name);
                    ty.and_then(|t| self.industries.get(t)).cloned()
                };
                if let Some(s) = scape {
                    return (s, Some(p));
                }
            }
        }
        let at = [ear[0], ear[1]];
        let ground = match game.world.depth_at(at) {
            // more than 20 steps of 12 deep is the sea
            Some(deep) if deep > 240.0 => "ASSS_TERRAIN_OCEAN",
            Some(_) => "ASSS_TERRAIN_LAKE",
            None => match game.world.material_at(at) {
                5..=7 => "ASSS_TERRAIN_BEACH",
                8..=12 => "ASSS_TERRAIN_MOUNTAIN",
                24 => "ASSS_FOREST_SELECT_AMB",
                28..=33 => "ASSS_TERRAIN_DESERT",
                _ => "ASSS_TERRAIN_GRASSLAND",
            },
        };
        (ground.into(), None)
    }

    /// Once a frame; `on`: no screen hides the world.
    pub fn tick(&mut self, sfx: &Sfx, game: &Game, ears: &Ears, on: bool, dt: f32, sizes: &[f32]) {
        let now = macroquad::time::get_time();
        let (scape, from) = self.choose(game, ears.at.to_array(), sizes);
        if !on || self.now.as_ref().is_none_or(|(s, _)| *s != scape) {
            for p in self.loops.drain(..) {
                p.leave(SCAPE_FADE, &mut self.loose);
            }
            for (_, turn) in self.others.drain(..) {
                if let Turn::Plays(p) = turn {
                    p.leave(SCAPE_FADE, &mut self.loose);
                }
            }
            self.now = None;
        }
        if on && self.now.is_none() {
            self.volume = self.scapes.get(&scape).map_or(1.0, |s| roll(s.volume));
            for script in self.scapes.get(&scape).into_iter().flat_map(|s| &s.scripts) {
                // it waits for the first time as well; one that does not go round is heard once, at once
                match self.pauses.get(script).filter(|_| sfx.scripts.get(script).is_some_and(|s| s.0.looped)) {
                    Some(&pause) => self.others.push((script.clone(), Turn::Waits(now + between(pause)))),
                    None => self.loops.extend(Playing::start(sfx, script, ears.at, SCAPE_FADE * 0.5).map(|p| p.within(self.volume))),
                }
            }
            self.now = Some((scape.clone(), from));
        }
        let at = from.map_or(ears.at, Vec3::from);
        for (script, turn) in &mut self.others {
            match turn {
                Turn::Waits(next) if now >= *next => {
                    let at = self.ahead.get(script).map_or(at, |&(a, b)| ears.at + Vec3::Y * gen_range(a, b));
                    *turn = Playing::once(sfx, script, at)
                        .map_or(Turn::Waits(f64::MAX), |p| Turn::Plays(p.within(self.volume).in_the_middle()));
                }
                Turn::Waits(_) => {}
                Turn::Plays(p) => {
                    p.tick(ears, dt, 1.0);
                    // the pause begins when it is over
                    if p.over() {
                        p.hold();
                        *turn = Turn::Waits(now + between(self.pauses[script]));
                    }
                }
            }
        }
        for p in &mut self.loops {
            p.at = at;
            p.tick(ears, dt, 1.0);
        }
        self.loops.retain(|p| !p.over());
        tick_loose(&mut self.loose, ears, dt);
    }
}

/// A pause of between so many seconds and so many.
fn between((a, b): (f64, f64)) -> f64 {
    gen_range(a, b.max(a + 0.01))
}

/// Seconds a city's song takes to come up and to die away (`fSoundscapeFadeoutTime`).
const SONG_FADE: f32 = 1.0;

/// Songs of cities: the nearest one plays a song of its own, or of its age when it has
/// none, from where it stands. Left alone the song dies away and waits there: it goes on when the
/// player comes back before another city was heard.
pub struct Music {
    rules: HashMap<String, Rule>,
    /// Songs of Assets/Sounds/CityMusic by their names.
    files: HashMap<String, PathBuf>,
    /// Which songs of a city (none: of cities without their own) at an age were heard.
    heard: HashMap<(Option<usize>, usize), Vec<bool>>,
    city: Option<usize>,
    now: Option<Song>,
    /// The song being read, from its script.
    coming: Option<(String, mpsc::Receiver<Clip>)>,
    leaving: Vec<Playing>,
}

struct Song {
    script: String,
    city: usize,
    sound: Playing,
}

/// Of the songs of a list the first not heard yet from a drawn one on; all anew once all were.
fn next_song(heard: &mut [bool], drawn: usize) -> usize {
    if heard.iter().all(|h| *h) {
        heard.fill(false);
    }
    let k = (0..heard.len()).map(|i| (drawn + i) % heard.len()).find(|&k| !heard[k]).unwrap_or(drawn);
    heard[k] = true;
    k
}

/// The file of a song, wherever it lies in Assets/Sounds/CityMusic; a mod may have it anywhere among
/// its sounds.
fn city_songs(install: &Path) -> HashMap<String, PathBuf> {
    let list = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let folders = ["Assets/Sounds", "Assets/Sounds/CityMusic"].map(|f| Folder::new(install, f));
    // (of songs of one name the last stays)
    let map = smr_game::files::map(install);
    let own = map.iter().flat_map(|m| m.files()).map(|(_, p)| p.to_path_buf());
    let all = folders
        .iter()
        .flat_map(|f| f.all().iter().rev())
        .flat_map(|d| list(d))
        .flat_map(|p| if p.is_dir() { list(&p) } else { vec![p] })
        .chain(own);
    all.filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mp3")))
        .filter_map(|p| Some((p.file_stem()?.to_str()?.to_lowercase(), p.clone())))
        .collect()
}

impl Music {
    pub fn new(install: &Path) -> Self {
        Self {
            rules: rules(install),
            files: city_songs(install),
            heard: HashMap::new(),
            city: None,
            now: None,
            coming: None,
            leaving: Vec::new(),
        }
    }

    /// The script of the song a city begins with.
    fn pick(&mut self, world: &World, city: usize, year: u32) -> Option<String> {
        let age = world.age(year);
        let id = &world.ages.get(age)?.id;
        let own: Vec<&String> = world.cities[city].songs.iter().filter(|s| s.1.contains(id)).map(|s| &s.0).collect();
        let (whose, list) = if own.is_empty() { (None, world.ages[age].songs.iter().collect()) } else { (Some(city), own) };
        if list.is_empty() {
            return None;
        }
        let heard = self.heard.entry((whose, age)).or_default();
        heard.resize(list.len(), false);
        Some(list[next_song(heard, gen_range(0, list.len()))].clone())
    }

    /// Reads a song on a thread of its own.
    fn read(&self, script: &str) -> Option<mpsc::Receiver<Clip>> {
        let path = self.files.get(&self.rules.get(script)?.file.to_lowercase())?.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || decode_mp3(&path).map(|clip| tx.send(clip)));
        Some(rx)
    }

    /// Once a frame; `on`: no screen hides the world. After one another song begins.
    pub fn tick(&mut self, game: &Game, ears: &Ears, on: bool, dt: f32) {
        if !on {
            self.stop();
        }
        let flat = |c: usize| (game.world.cities[c].pos[0] - ears.at.x).hypot(game.world.cities[c].pos[1] - ears.at.y);
        let all = if on && ears.gains[MUSIC] > 0.0 { game.world.cities.len() } else { 0 };
        let near = (0..all).min_by(|&a, &b| flat(a).total_cmp(&flat(b))).filter(|&c| flat(c) < CITY_REACH);
        if near != self.city {
            self.city = near;
            self.coming = None;
            if let Some(s) = &mut self.now {
                s.sound.fades(0.0, SONG_FADE);
            }
            if let Some(city) = near {
                let same = self.now.as_ref().filter(|s| s.city == city).map(|s| s.script.clone());
                let script = same.or_else(|| self.pick(&game.world, city, game.calendar.year));
                match &mut self.now {
                    Some(s) if Some(&s.script) == script.as_ref() => {
                        s.city = city;
                        s.sound.fades(1.0, SONG_FADE);
                    }
                    _ => {
                        if let Some(mut old) = self.now.take() {
                            old.sound.rests = false;
                            self.leaving.push(old.sound);
                        }
                        self.coming = script.and_then(|s| Some((s.clone(), self.read(&s)?)));
                    }
                }
            }
        }
        if let (Some((script, rx)), Some(city)) = (&self.coming, self.city) {
            match rx.try_recv() {
                Ok(clip) => {
                    let mut sound = Playing::of(&self.rules[script], clip, ears.at, SONG_FADE);
                    sound.rests = true;
                    eprintln!("song: {script}");
                    self.now = Some(Song { script: script.clone(), city, sound });
                    self.coming = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.coming = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if let Some(s) = &mut self.now {
            s.sound.at = game.seen_at(s.city).into();
            s.sound.tick(ears, dt, 1.0);
        }
        tick_loose(&mut self.leaving, ears, dt);
    }

    /// The cities are those of another game: the song dies away.
    pub fn forget(&mut self) {
        self.stop();
        self.heard.clear();
    }

    /// The song dies away for good.
    fn stop(&mut self) {
        if let Some(mut old) = self.now.take() {
            old.sound.rests = false;
            old.sound.fades(0.0, SONG_FADE);
            self.leaving.push(old.sound);
        }
        (self.city, self.coming) = (None, None);
    }

    /// Silent and still until the next [`Self::tick`].
    pub fn hold(&mut self) {
        for p in self.now.iter_mut().map(|s| &mut s.sound).chain(&mut self.leaving) {
            p.hold();
        }
    }
}

/// The main menu's song (`AS2D_OPENING_MENU`): it goes round until this is dropped, then dies away.
/// The thread that draws is busy with the map by then, so it has one of its own.
pub struct MenuSong {
    volume: Arc<AtomicU32>,
    over: Arc<AtomicBool>,
}

impl MenuSong {
    pub fn new(install: &Path, volume: f32) -> Self {
        let song = Self { volume: Arc::new(volume.to_bits().into()), over: Arc::default() };
        let (volume, over, install) = (song.volume.clone(), song.over.clone(), install.to_path_buf());
        std::thread::spawn(move || {
            let rule = rules(&install).remove("AS2D_OPENING_MENU").unwrap_or_default();
            let file = smr_game::files::file(&install, &format!("Assets/Sounds/Soundtracks/{}.mp3", rule.file));
            let Some(clip) = decode_mp3(&file) else { return };
            let song = voice::play(&clip, true, HELD);
            let (mut left, mut sent) = (1.0, HELD);
            while left > 0.0 {
                if over.load(Ordering::Relaxed) {
                    left -= 0.02 / SONG_FADE;
                }
                let k = loud(rule.volume[1] * f32::from_bits(volume.load(Ordering::Relaxed)) * left);
                let tone = if crate::pace::left() { HELD } else { Tone { sides: [k; 2], speed: 1.0, echo: 0.0 } };
                if tone != sent {
                    song.set(tone);
                    sent = tone;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            song.stop();
        });
        song
    }

    /// Volume of the music (options).
    pub fn set_volume(&self, volume: f32) {
        self.volume.store(volume.to_bits(), Ordering::Relaxed);
    }
}

impl Drop for MenuSong {
    fn drop(&mut self) {
        self.over.store(true, Ordering::Relaxed);
    }
}

fn decode_mp3(path: &Path) -> Option<Clip> {
    let d = nanomp3::decode_all::<f32>(&std::fs::read(path).ok()?);
    let channels = match d.channels? {
        nanomp3::Channels::Stereo => 2,
        nanomp3::Channels::Mono => 1,
    };
    Clip::new(d.samples.iter().map(|v| (v.clamp(-1.0, 1.0) * 32767.0) as i16).collect(), channels, d.sample_rate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "needs the original game"]
    fn places_have_the_sounds_of_the_original() {
        let install = smr_game::world::install_dir();
        let a = Ambience::new(&install);
        assert_eq!(a.scapes.len(), 18);
        assert_eq!([a.scapes["ASSS_CITY_LATE_LARGE_AMB"].volume, a.scapes["ASSS_CITY_LATE_SMALL_AMB"].volume], [[0.8; 2], [1.0; 2]]);
        assert_eq!(a.scapes["ASSS_TERRAIN_DESERT"].scripts, ["AS3D_SS_DESERT_BED_LP", "AS3D_SS_DESERT_HAWK", "AS3D_SS_DESERT_SAND"]);
        assert_eq!(a.pauses["AS3D_SS_BIRD"], (5.0, 8.0));
        assert_eq!(a.ahead.iter().map(|(s, d)| (s.as_str(), *d)).collect::<Vec<_>>(), [("AS3D_SS_BIRD", (500.0, 1000.0))]);
        assert!(!a.pauses.contains_key("AS3D_SS_DESERT_BED_LP"));
        let g = smr_game::game::Game::new(smr_game::world::World::load_us_east(&install).unwrap());
        let city = g.producers[0].pos;
        let size = if g.producers[0].level < 2 { "SMALL" } else { "LARGE" };
        assert_eq!(a.choose(&g, city, &[500.0; 50]), (format!("ASSS_CITY_EARLY_{size}_AMB"), Some(city)));
        assert!(a.choose(&g, [city[0], city[1], city[2] + 2500.0], &[]).0.starts_with("ASSS_"), "too high above the city: the ground");
        assert_eq!(a.choose(&g, [city[0], city[1], city[2] + 2500.0], &[]).1, None);
        // near the edge of a big city it is heard before a smaller one whose middle is as far
        let two = |k: usize| g.world.cities[k].pos;
        let (p, q) = (two(0), two(1));
        let between = [(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5, 700.0];
        let edge = |k: usize, s: f32| g.away_from(k, between, s);
        assert!((edge(0, 0.0) - edge(1, 0.0)).abs() < 100.0);
        assert!(edge(0, 1200.0) < edge(1, 300.0) && edge(0, 300.0) > edge(1, 1200.0));
    }

    #[test]
    fn what_comes_now_and_then_ends() {
        // as the horns of a city are in Audio3DScripts.xml: they go round, with 5 to 10 seconds between
        let rule = Rule { volume: [1.0; 2], near: [300.0; 2], far: [7000.0; 2], looped: true, ..Rule::default() };
        let clip = Clip::new(vec![1000; 4410], 1, 44100).unwrap();
        let ears = Ears::new(vec3(0.0, -100.0, 100.0), Vec3::ZERO, [1.0; 4], false);
        let mut loose = vec![Playing::through(&rule, clip, ears.at)];
        tick_loose(&mut loose, &ears, 0.05);
        assert_eq!(loose.len(), 1);
        tick_loose(&mut loose, &ears, 0.06);
        assert!(loose.is_empty(), "a tenth of a second long, it still plays");
    }

    #[test]
    fn a_sound_half_faded_in_takes_all_its_time_to_die_away() {
        let ears = Ears::new(vec3(0.0, -10.0, 10.0), Vec3::ZERO, [1.0; 4], false);
        let rule = Rule { volume: [1.0; 2], looped: true, ..Rule::default() };
        let mut p = Playing::of(&rule, Clip::new(vec![0; 441], 1, 44100).unwrap(), ears.at, 2.0);
        p.tick(&ears, 0.7, 1.0);
        let mut loose = Vec::new();
        p.leave(3.0, &mut loose);
        tick_loose(&mut loose, &ears, 1.5);
        assert!((loose[0].fade - 0.175).abs() < 1e-4, "{}", loose[0].fade);
        tick_loose(&mut loose, &ears, 1.4);
        assert_eq!(loose.len(), 1);
        tick_loose(&mut loose, &ears, 0.11);
        assert!(loose.is_empty());
    }

    #[test]
    fn sounds_are_as_loud_as_the_original_plays_them() {
        assert_eq!([1.0, 0.5, 0.0].map(|v| (loud(v) * 1000.0).round()), [812.0, 256.0, 0.0]);
        // looking north from 7071 away: the ears are 857 under the spot looked at
        let ears = Ears::new(vec3(100.0, -5000.0, 5000.0), vec3(100.0, 0.0, 0.0), [1.0; 4], false);
        assert!(ears.at.distance(vec3(100.0, 0.0, -857.1)) < 0.1, "{}", ears.at);
        let side = |way: Vec3| ears.sides(ears.at + way).map(|s| (s * ears.reach(ears.at + way, 500.0, 7000.0) * 1000.0).round());
        assert_eq!(side(Vec3::Z * 500.0), [707.0, 707.0]);
        assert_eq!(side(Vec3::ZERO), [707.0, 707.0]);
        assert_eq!(side(Vec3::Y * 500.0), [674.0, 674.0]);
        assert_eq!(side(Vec3::X * 500.0), [504.0, 803.0]);
        assert_eq!(side(Vec3::Y * -500.0), [674.0, 674.0]);
        assert_eq!(side(Vec3::Z * -500.0), [544.0, 544.0]);
        assert_eq!(side(Vec3::Y * 1000.0), [337.0, 337.0]);
        assert_eq!(side(Vec3::Y * 7000.0), [0.0, 0.0]);
        // as the original hands them to its library: bells of a city 715.576 from the ears
        let from = ears.at + Vec3::Y * 715.576;
        let rule = |v: f32| Rule { volume: [v; 2], ..Rule::default() };
        let heard = |v: f32, near: f32| {
            let p = Playing::through(&rule(v), Clip::new(vec![0; 441], 1, 44100).unwrap(), from).within(0.8);
            (p.level(ears.lost(from, near, 7000.0), 1.0) * 1e5).round()
        };
        assert_eq!([heard(0.39, 852.0), heard(0.26, 752.0), heard(0.42, 481.0), heard(0.33, 497.0)], [12168.0, 5408.0, 13919.0, 8568.0]);
        // one far away is silent before the end of its reach
        let far = ears.at + Vec3::Y * 6000.0;
        assert_eq!(
            Playing::through(&rule(0.7), Clip::new(vec![0; 441], 1, 44100).unwrap(), far).level(ears.lost(far, 300.0, 7000.0), 1.0),
            0.0
        );
    }

    #[test]
    #[ignore = "needs the original game"]
    fn cities_have_songs_of_their_age() {
        // no song twice before all were heard
        let mut heard = [false; 3];
        assert_eq!([2, 2, 2, 1].map(|drawn| next_song(&mut heard, drawn)), [2, 0, 1, 1]);
        let install = smr_game::world::install_dir();
        let world = World::load_us_east(&install).unwrap();
        assert_eq!([1830, 1880, 1881, 1930, 1931, 2100].map(|y| world.age(y)), [0, 0, 1, 1, 2, 2]);
        let mut music = Music::new(&install);
        let city = |name| world.cities.iter().position(|c| c.name == name).unwrap();
        assert_eq!(music.pick(&world, city("New York"), 1850).unwrap(), "AS3D_ERA_EARLY_CM_A_TRAIN_EARLY");
        assert_eq!(music.pick(&world, city("New York"), 1950).unwrap(), "AS3D_ERA_LATE_CM_A_TRAIN_LATE");
        assert!(world.ages.iter().all(|a| a.songs.len() > 20));
        let all = world.cities.iter().flat_map(|c| &c.songs).map(|s| &s.0).chain(world.ages.iter().flat_map(|a| &a.songs));
        let mut silent: Vec<&str> = all
            .filter(|s| music.rules.get(*s).is_none_or(|r| !music.files.contains_key(&r.file.to_lowercase())))
            .map(String::as_str)
            .collect();
        silent.sort();
        silent.dedup();
        // (not in the original's files either)
        assert_eq!(silent, [""; 0]);
        // the carols of a map that a mod brings lie among the mod's other sounds
        if smr_game::files::mods(&install).iter().any(|m| m.id == "SMRI") {
            assert!(music.files.contains_key(&music.rules["AS3D_SANTA_HARK"].file.to_lowercase()));
        }
    }

    #[test]
    #[ignore = "needs the original game"]
    fn animations_and_recordings_are_all_found() {
        let install = smr_game::world::install_dir();
        let Ok(assets) = Assets::open(&install) else { return };
        let (said, rules) = (said(&assets), rules(&install));
        let has = |s: &str| said.iter().any(|x| x == s);
        assert!(has("AS3D_AMERICAN_BELL") && has("AS3D_AMERICAN_WHISTLE") && has("AS3D_TGV_WHISTLE") && has("AS3D_PLANET_BELL"));
        assert!(!has("AS3D_TGV_BELL"), "it has none");
        let machines =
            said.iter().filter(|s| s.starts_with("AS3D_IMPROV_") && rules.contains_key(*s)).collect::<std::collections::HashSet<_>>();
        assert!(machines.len() > 60, "{}", machines.len());
        // all the recordings of a sound, without a gap in their numbers
        assert_eq!(variants(&assets, "no such sound"), [""; 0]);
        let most = rules.values().map(|r| variants(&assets, &r.file)).max_by_key(Vec::len).unwrap();
        assert!(most.len() > 4 && most.iter().enumerate().all(|(k, w)| w.ends_with(&format!("-{k:03}.wav"))), "{most:?}");
        // every shout has one
        for (id, r) in rules.iter().filter(|r| r.0.starts_with("AS3D_ALL_ABOARD")) {
            assert!(!variants(&assets, &r.file).is_empty(), "{id}");
        }
    }
}
