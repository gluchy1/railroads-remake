//! Our passenger and mail cars ride on the bogies of the game's second model.
use crate::bake::Area;
use crate::car_paint;
use crate::model::{Binding, Couplings, SubMesh, Xf};
use crate::raise::Raise;
use crate::wagon_model::Mesh;
use std::ops::Range;
use std::sync::Arc;

pub const LONG: f32 = 300.0;
/// Freight cars grow less: real ones are shorter than coaches.
pub const LONG_FREIGHT: f32 = 255.0;
/// Game units per unit of the drawing, the same for both lengths.
pub(crate) const SCALE: f32 = 2.15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// Stainless steel, American.
    Silver,
    /// Dark riveted steel with a raised roof, American.
    Heavy,
    EarlyEurope,
    LateEurope,
    /// Freight cars from 1900 on, boxcars of wood.
    OldFreight,
    /// The same with boxcars of steel, from 1935 on.
    Freight,
    /// The same from 1950 on, with later cars for motor cars and grain.
    LateFreight,
    /// Wooden, with a raised roof, American.
    Wood,
    /// The first of all, with wheels of their own.
    FirstAmerica,
    /// Those with the panels of road coaches.
    FirstEurope,
    /// Coaches with a door to each compartment, from 1845 on.
    PlainEurope,
    /// Those of 1860 to 1899, with rounded panels.
    WoodEurope,
    /// Freight cars before 1900: American, and European on four wheels.
    FirstFreight,
    EuropeFreight,
    /// Vans of Europe that kept to four wheels after 1900: those for fish.
    FourWheels,
}

/// The roofs of our cars lie about 100, 106, 110 and 113 game units above the rails.
const LOW: u8 = 0;
const MEDIUM: u8 = 1;
const HIGH: u8 = 2;
const TOP: u8 = 3;

/// The first cars have roofs at 88, 92, 96 and 100, since the first engines are lower.
const FIRST_ROOFS: [f32; 4] = [88.0, 92.0, 96.0, 100.0];
/// And those of `WoodEurope`.
const WOOD_ROOFS: [f32; 4] = [100.0, 104.0, 107.0, 109.5];

/// Which cars go behind which engine, by the file of its model. All others and the TGV keep the game's
/// cars, and so does the Holiday Special.
/// The French Class 141 has the model of the Mikado: the year it came out tells them apart.
/// The last is how high they are: the game's engines differ more in height than real ones do.
const BEHIND: &[(&str, Range<i32>, Family, u8)] = &[
    ("0_4_0_Grasshopper", 1828..1860, Family::FirstAmerica, LOW),
    ("4_2_0_Norris", 1828..1860, Family::FirstAmerica, LOW),
    ("4_4_0_American", 1828..1860, Family::FirstAmerica, HIGH),
    ("2_6_0_Mogul", 1828..1860, Family::FirstAmerica, TOP),
    ("2_2_0_Planet", 1828..1860, Family::FirstEurope, LOW),
    ("2_2_2_Patentee", 1828..1860, Family::FirstEurope, LOW),
    ("2_2_2_Beuth", 1828..1860, Family::FirstEurope, MEDIUM),
    ("4_2_2_IronDuke", 1828..1860, Family::PlainEurope, MEDIUM),
    ("4_2_0_Crampton", 1828..1860, Family::PlainEurope, MEDIUM),
    ("2_4_0_Medoc", 1828..1860, Family::PlainEurope, MEDIUM),
    ("0_6_0_DX_Goods", 1828..1860, Family::PlainEurope, HIGH),
    ("4_6_0_TenWheeler", 1860..1900, Family::Wood, MEDIUM),
    ("4_2_2_Stirling", 1860..1900, Family::WoodEurope, LOW),
    ("2_4_2_Class121", 1860..1900, Family::WoodEurope, LOW),
    ("2-8-0_Consolidation", 1860..1900, Family::Wood, HIGH),
    ("4_4_0_S3", 1860..1900, Family::WoodEurope, MEDIUM),
    ("4_2_2_Spinner", 1860..1900, Family::WoodEurope, LOW),
    ("4_4_0_ClaudHamilton", 1860..1900, Family::WoodEurope, TOP),
    ("4_6_2_Pacific", 1900..1935, Family::Heavy, MEDIUM),
    ("ES1", 1900..1935, Family::Heavy, MEDIUM),
    ("2_8_2_Mikado", 1900..1935, Family::Heavy, MEDIUM),
    ("P5A", 1900..1935, Family::Heavy, MEDIUM),
    ("EMD_F3_A", 1935..i32::MAX, Family::Silver, HIGH),
    ("4_8_4_GS_2", 1935..i32::MAX, Family::Silver, HIGH),
    ("EMD_GP38_2", 1935..i32::MAX, Family::Silver, MEDIUM),
    ("4_6_0_P8", 1900..1950, Family::EarlyEurope, LOW),
    ("0_8_0_WebbCompound", 1900..1950, Family::EarlyEurope, MEDIUM),
    ("4_4_2_deGlehnAtlantic", 1900..1950, Family::EarlyEurope, MEDIUM),
    ("Ge66Crocodile", 1900..1950, Family::EarlyEurope, HIGH),
    ("4_6_2_A1", 1900..1950, Family::EarlyEurope, LOW),
    ("4_6_2_Class01", 1900..1950, Family::EarlyEurope, LOW),
    ("4_6_2_NordPacific", 1900..1950, Family::EarlyEurope, TOP),
    ("4_6_2_A4", 1900..1950, Family::EarlyEurope, LOW),
    ("1Do1_E18", 1900..1950, Family::EarlyEurope, TOP),
    ("2_8_2_Mikado", 1935..1950, Family::EarlyEurope, HIGH),
    ("V200_BB", 1950..i32::MAX, Family::LateEurope, TOP),
    ("1_Co_1_Class40", 1950..i32::MAX, Family::LateEurope, MEDIUM),
    // the same engine in the Windows version
    ("1-Co-1_Class44", 1950..i32::MAX, Family::LateEurope, MEDIUM),
    ("BoBoBo_RE66", 1950..i32::MAX, Family::LateEurope, TOP),
];

/// The same for engines of the mod SMR Intercontinental. Its BNSF engines have cars of their own.
const BEHIND_OF_SMRI: &[(&str, Range<i32>, Family, u8)] = &[
    ("santafe_superchief_red", 1935..i32::MAX, Family::Silver, HIGH),
    ("santafe_superchief_black", 1935..i32::MAX, Family::Silver, HIGH),
    ("santafe_superchief_green", 1935..i32::MAX, Family::Silver, HIGH),
    ("santafe_superchief_yellow", 1935..i32::MAX, Family::Silver, HIGH),
    ("EMD_GP7", 1935..i32::MAX, Family::Silver, MEDIUM),
    // on its map of America, the Hudson of the New York Central and the GG1 of the Pennsylvania
    ("4_6_4_ny", 1900..1950, Family::Heavy, LOW),
    ("gg1", 1900..1950, Family::Heavy, MEDIUM),
];

/// Styles of the wooden cars: `car_variant` finds the game's first cars by this one.
pub const WOOD: &str = "_wood";
const WOOD_ON_BOGIES: &str = "_wood_bogies";

impl Family {
    const ALL: [Self; 15] = [
        Self::Silver,
        Self::Heavy,
        Self::EarlyEurope,
        Self::LateEurope,
        Self::OldFreight,
        Self::Freight,
        Self::LateFreight,
        Self::Wood,
        Self::FirstAmerica,
        Self::FirstEurope,
        Self::PlainEurope,
        Self::WoodEurope,
        Self::FirstFreight,
        Self::EuropeFreight,
        Self::FourWheels,
    ];

    /// The cars sold for an engine in `year`.
    pub fn behind(engine: &crate::world::Engine, year: u32) -> Option<Self> {
        let row = Self::row(engine);
        // the wooden ones go on the game's first cars too
        let fits = |f: &Self| engine.car == "_v2" || (*f == Self::Wood || f.is_first()) && engine.car == "_v1";
        row.map(|r| r.2).filter(|f| fits(f) && year >= f.since())
    }

    fn row(engine: &crate::world::Engine) -> Option<&'static (&'static str, Range<i32>, Self, u8)> {
        let model = crate::assets::stem(&engine.kfm).rsplit(['/', '\\']).next().unwrap_or_default();
        BEHIND.iter().chain(BEHIND_OF_SMRI).find(|(name, came, ..)| model.eq_ignore_ascii_case(name) && came.contains(&engine.year))
    }

    /// How high its cars are behind an engine.
    pub fn height(engine: &crate::world::Engine) -> u8 {
        Self::row(engine).map_or(LOW, |r| r.3)
    }

    /// The same of the goods cars from before 1900, whose roofs go by `FIRST_ROOFS`.
    pub fn height_of_goods(engine: &crate::world::Engine) -> u8 {
        let later = Self::row(engine).is_some_and(|r| !r.2.is_first() || r.2 == Self::WoodEurope);
        Self::height(engine).saturating_add(if later { 2 } else { 0 }).min(TOP)
    }

    /// How high a car of this style is behind an engine, if it is one of ours.
    pub fn height_of(style: &str, engine: &crate::world::Engine) -> u8 {
        match Self::named(style) {
            Some(Self::FirstFreight | Self::EuropeFreight) => Self::height_of_goods(engine),
            Some(f) if !f.is_freight() => Self::height(engine),
            _ => LOW,
        }
    }

    /// One of those that are made for the height and have wheels of their own.
    pub fn is_first(self) -> bool {
        matches!(
            self,
            Self::FirstAmerica | Self::FirstEurope | Self::PlainEurope | Self::WoodEurope | Self::FirstFreight | Self::EuropeFreight
        )
    }

    /// What makes the drawing of its cars that high. The numbers are chosen so that the strip lies on
    /// plain wall and rivets and grooves go on at the same distance.
    pub(crate) fn raise(self, height: u8) -> Raise {
        let (top, band, roof) = match self {
            Self::Silver => (18.97, [38.4, 39.0], [39.0, 47.4]),
            Self::Heavy => (20.73, [36.5, 36.9], [37.9, 42.0]),
            Self::EarlyEurope => (20.73, [37.25, 38.0], [38.85, 46.2]),
            Self::LateEurope => (21.03, [37.45, 38.4], [38.95, 45.7]),
            _ => (21.03, [35.6, 35.95], [36.95, 40.4]),
        };
        let more = match (self, height) {
            (_, LOW) | (Self::OldFreight | Self::Freight | Self::LateFreight, _) => [0.0; 3],
            (Self::Silver, MEDIUM) => [2.027, 0.0, 0.0],
            (Self::Silver, _) => [2.027, 0.0, 1.5],
            (Self::Heavy, _) => [1.65, 0.0, 0.0],
            (Self::EarlyEurope, MEDIUM) => [1.9, 0.55, 0.6],
            (Self::EarlyEurope, HIGH) => [1.9, 1.4, 1.4],
            (Self::EarlyEurope, _) => [1.9, 2.4, 2.0],
            (Self::LateEurope, MEDIUM) => [1.208, 1.2, 1.2],
            (Self::LateEurope, HIGH) => [1.208, 2.2, 1.8],
            (Self::LateEurope, _) => [1.208, 3.2, 2.45],
            (Self::Wood, MEDIUM) => [1.5, 0.4, 0.6],
            (Self::Wood, _) => [2.2, 0.9, 1.0],
            _ => [0.0; 3],
        };
        Raise { repeat: [top, more[0]], band: (band, more[1]), roof: (roof, more[2]) }
    }

    /// The freight cars sold in `year` for an engine, if ours take the place of the game's `car` of this style.
    pub fn hauled(engine: &crate::world::Engine, style: &str, car: &str, year: u32) -> Option<Self> {
        let first = if Self::european(engine) { Self::EuropeFreight } else { Self::FirstFreight };
        let live = crate::early_stock::load(car);
        let family = match style {
            // (from 1900 on an old engine too pulls the new cars, where there is none older)
            "_v1" if year >= Self::OldFreight.since() && (crate::freight::load(car).is_none() || live.is_some()) => Self::OldFreight,
            "_v1" => first,
            "_v2" if year < Self::OldFreight.since() => first,
            "_v2" if year < Self::Freight.since() => Self::OldFreight,
            "_v2" if year < Self::LateFreight.since() => Self::Freight,
            "_v2" => Self::LateFreight,
            _ => return None,
        };
        // (before 1900 there are not cars for all of it)
        let ours = if family.is_first() { is_first_freight(car) } else { is_freight(car) };
        let vans = live == Some(crate::early_stock::Load::Fish) && !family.is_first() && Self::from_europe(engine);
        ours.then_some(if vans { Self::FourWheels } else { family })
    }

    /// The same on a map of Europe, where the first American engines ran too: the Norris is the only
    /// one that France has before 1852.
    pub fn in_europe(self) -> Self {
        match self {
            Self::FirstAmerica => Self::FirstEurope,
            Self::FirstFreight => Self::EuropeFreight,
            f => f,
        }
    }

    /// Do these engines, those of a map, all come from Europe but for the Norris?
    pub fn is_europe(engines: &[crate::world::Engine]) -> bool {
        let american = |e: &crate::world::Engine| Self::row(e).is_some_and(|r| r.2 == Self::FirstAmerica && r.0 != "4_2_0_Norris");
        engines.iter().any(Self::european) && !engines.iter().any(american)
    }

    /// Is it one of the engines of Europe before 1900?
    fn european(engine: &crate::world::Engine) -> bool {
        Self::row(engine).is_some_and(|r| matches!(r.2, Self::FirstEurope | Self::PlainEurope | Self::WoodEurope))
    }

    /// Or of any age?
    fn from_europe(engine: &crate::world::Engine) -> bool {
        Self::european(engine) || Self::row(engine).is_some_and(|r| matches!(r.2, Self::EarlyEurope | Self::LateEurope))
    }

    fn is_freight(self) -> bool {
        matches!(self, Self::OldFreight | Self::Freight | Self::LateFreight | Self::FirstFreight | Self::EuropeFreight | Self::FourWheels)
    }

    /// The first year they are sold in.
    fn since(self) -> u32 {
        match self {
            Self::Silver | Self::Freight => 1935,
            Self::Heavy | Self::EarlyEurope | Self::OldFreight | Self::FourWheels => 1900,
            Self::LateEurope | Self::LateFreight => 1950,
            Self::Wood | Self::WoodEurope => 1860,
            _ => 0,
        }
    }

    /// The same for a car on the bogies of the game's second cars. The first have two axles, too few
    /// for a long car.
    pub fn on_bogies(self) -> &'static str {
        if self == Self::Wood { WOOD_ON_BOGIES } else { self.style() }
    }

    /// What a car's body calls it, in saves too.
    pub fn style(self) -> &'static str {
        match self {
            Self::Silver => "_steel",
            Self::Heavy => "_heavy",
            Self::EarlyEurope => "_europe_early",
            Self::LateEurope => "_europe_late",
            Self::OldFreight => "_freight_1900",
            Self::Freight => "_freight_1935",
            Self::LateFreight => "_freight_1950",
            Self::Wood => WOOD,
            Self::FirstAmerica => "_america_1830",
            Self::FirstEurope => "_europe_1830",
            Self::PlainEurope => "_europe_1845",
            Self::WoodEurope => "_europe_1860",
            Self::FirstFreight => "_freight_1830",
            Self::EuropeFreight => "_freight_europe_1830",
            Self::FourWheels => "_freight_europe_1900",
        }
    }

    pub fn named(style: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.style() == style || f.on_bogies() == style)
    }

    /// The colour of its cars on a train for which `cars` was chosen.
    fn painted(self, cars: Option<u8>) -> [u8; 3] {
        // (of the freight cars only some ask for it, see `Size::chosen`)
        let chosen = cars.and_then(|k| car_paint::ALL.get(usize::from(k)));
        chosen.map_or(self.paint(), |p| p.rgb)
    }

    /// The colour of the body. Of the silver cars it paints the letter board alone, and only where another
    /// was chosen. Each freight car has its own.
    fn paint(self) -> [u8; 3] {
        match self {
            Self::Silver => car_paint::SILVER.rgb,
            f if f.is_freight() => [255; 3],
            Self::FirstEurope | Self::PlainEurope | Self::WoodEurope => car_paint::MAROON.rgb,
            Self::Heavy | Self::EarlyEurope | Self::FirstAmerica => car_paint::DARK_GREEN.rgb,
            Self::LateEurope => car_paint::DARK_BLUE.rgb,
            _ => car_paint::RED.rgb,
        }
    }
}

/// Which of our cars, in what colour, how long and how high.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    family: Family,
    paint: [u8; 3],
    len: f32,
    back: f32,
    height: u8,
}

impl Size {
    /// `cars`: the colour chosen for its train.
    pub fn of(car: &crate::economy::Car, cars: Option<u8>) -> Option<Self> {
        let b = car.body.as_ref()?;
        let family = Family::named(&b.style).filter(|_| (160.0..=LONG).contains(&b.len))?;
        Some(Self { family, paint: family.painted(cars), len: b.len, back: b.back, height: b.height.min(TOP) })
    }

    /// Does it take a colour?
    pub fn painted(self) -> bool {
        !self.family.is_freight()
    }

    /// The same of the car for `file`: all our freight cars take one too.
    pub fn painted_as(self, file: &str) -> bool {
        self.painted() || self.family.is_freight() && is_freight(file)
    }

    /// The colour the car for `file` is sold in, if it can be given another.
    pub fn own_paint(self, file: &str) -> Option<[u8; 3]> {
        let size = Self { paint: self.family.paint(), ..self };
        let freight = || match self.family {
            f @ (Family::FirstFreight | Family::EuropeFreight) => crate::freight::first_paint(file, f == Family::EuropeFreight),
            Family::FourWheels => crate::freight::first_paint(file, true),
            f => {
                crate::freight::own_paint(file, f == Family::OldFreight).or_else(|| crate::shown::own_paint(file, f == Family::LateFreight))
            }
        };
        self.painted_as(file).then(|| if self.family.is_freight() { freight() } else { Some(size.coat(file)) }).flatten()
    }

    /// The colour chosen for a freight car or a silver one.
    pub(crate) fn chosen(self) -> Option<[u8; 3]> {
        Some(self.paint).filter(|&p| p != self.family.paint())
    }

    /// The place of its colour in `car_paint::ALL`.
    pub fn colour(self) -> Option<usize> {
        car_paint::ALL.iter().position(|p| p.rgb == self.paint)
    }

    /// Is there one of ours for the game's `file`?
    pub fn fits(self, file: &str) -> bool {
        let first = crate::assets::stem(file).to_ascii_lowercase().ends_with("_v1");
        let live = crate::early_stock::load(file);
        if self.family == Family::FourWheels {
            return !first && live == Some(crate::early_stock::Load::Fish);
        }
        if self.family.is_freight() {
            return if self.family.is_first() { first && is_first_freight(file) } else { !first && is_freight(file) };
        }
        if self.family.is_first() {
            return is_mail(file).is_some() && first;
        }
        is_mail(file).is_some() && (self.family == Family::Wood || !first)
    }

    pub(crate) fn len(self) -> f32 {
        self.len
    }

    /// Its back end from its origin.
    pub(crate) fn back(self) -> f32 {
        self.back
    }

    /// Its middle from its origin.
    pub(crate) fn centre(self) -> f32 {
        self.back + self.len * 0.5
    }

    /// How high the roof of one of the first cars is.
    fn roof(self) -> f32 {
        let all = if self.family == Family::WoodEurope { WOOD_ROOFS } else { FIRST_ROOFS };
        all[usize::from(self.height)]
    }

    /// What cars of all colours have in common.
    pub fn shape(self, file: &str) -> String {
        // (no `|` before it: what comes after one is a picture of the shape before)
        let board = if self.has_board() { "board" } else { "" };
        format!("{file}|{}|{}|{}|{}{board}", self.family.style(), self.len, self.back, self.height)
    }

    /// Is it a silver car with a letter board in the colour chosen?
    fn has_board(self) -> bool {
        self.family == Family::Silver && self.chosen().is_some()
    }

    /// The colour of the body of `file`. Wooden mail cars are brown where none was chosen.
    fn coat(self, file: &str) -> [u8; 3] {
        if !self.painted_as(file) {
            return self.family.paint();
        }
        let brown = self.family == Family::Wood && self.paint == car_paint::RED.rgb && is_mail(file) == Some(true);
        if brown { car_paint::BROWN.rgb } else { self.paint }
    }

    pub fn key(self, file: &str) -> String {
        let [r, g, b] = self.coat(file);
        format!("{file}|{}|{r:02x}{g:02x}{b:02x}|{}|{}|{}", self.family.style(), self.len, self.back, self.height)
    }

    /// Each bogie moves with its end of the car, pivot and wheels together.
    pub fn fit(self, c: &mut Couplings) -> [f32; 2] {
        if (c.length(), c.back) == (self.len, self.back) {
            return [0.0; 2];
        }
        let front = self.back + self.len;
        let by = [front - c.front, self.back - c.back];
        c.pivots[0] += by[0];
        c.pivots[1] += by[1];
        (c.front, c.back) = (front, self.back);
        by
    }
}

fn wheels(p: &mut SubMesh, by: [f32; 2]) {
    if by == [0.0; 2] {
        return;
    }
    // A bone may turn wheels at both ends. Give the back ones a copy with its own offset.
    if let Binding::Rigid(node) = p.binding {
        p.binding = Binding::Skin(vec![(node, Xf::ID)], vec![vec![(0, 1.0)]; p.positions.len()], None);
    }
    if let Binding::Skin(bones, weights, _) = &mut p.binding {
        let n = bones.len();
        bones.extend_from_within(..);
        for (w, v) in weights.iter_mut().zip(&p.positions) {
            if v[1] < 0.0 {
                for (b, _) in w {
                    *b += n as u16;
                }
            }
        }
        p.spread = [vec![by[0]; n], vec![by[1]; n]].concat();
    }
    for v in &mut p.positions {
        v[1] += by[usize::from(v[1] < 0.0)];
    }
}

/// Keep the node and its material: the animations still hide it and light it. It moves with `bone`.
/// `turn`: 1, or -1 for a car the other way round.
pub(crate) fn put(p: &mut SubMesh, mesh: &Mesh, world: &[Xf], bone: usize, centre: f32, texture: &str, turn: f32) {
    let back = world[bone].back();
    p.binding = Binding::Rigid(bone);
    p.positions = mesh.positions.iter().map(|&[x, y, z]| [-y * SCALE * turn, centre + x * SCALE * turn, z * SCALE]).collect();
    p.normals = mesh.normals.iter().map(|&[x, y, z]| [-y * turn, x * turn, z]).collect();
    p.rest = p.positions.iter().map(|&v| back.apply(v)).collect();
    p.rest_normals = p.normals.iter().map(|&v| back.apply_dir(v)).collect();
    p.colors = vec![[1.0; 4]; p.positions.len()];
    p.raw_colors.clone_from(&p.colors);
    (p.uvs, p.triangles) = (mesh.uvs.clone(), mesh.triangles.clone());
    p.texture = Some(texture.to_string());
}

/// A picture for the card.
pub(crate) enum Picture {
    /// Its size and RGBA8.
    Plain([usize; 2], Vec<u8>),
    /// A DDS file.
    Packed(Vec<u8>),
}

pub(crate) fn dot(v: [u8; 4]) -> Picture {
    Picture::Plain([1, 1], v.to_vec())
}

/// What a car is made of apart from its pictures, the same in all colours.
pub(crate) struct Shape {
    pub shell: Mesh,
    pub windows: Mesh,
    /// What lies in an open car.
    pub load: Option<Mesh>,
    pub painted: Painted,
    /// Of a car that came out of `bake`: its surface, for more colours.
    pub layers: Option<crate::bake::Layers>,
    /// Its own wheels in place of the game's.
    pub gear: Option<crate::early_model::Gear>,
}

pub(crate) struct Painted {
    /// The big doors of a mail car or boxcar, which are shut when it is full, and what is seen where they
    /// are open.
    pub doors: Option<[Mesh; 2]>,
    /// The glass of an empty car, all but that of those doors.
    pub dark: Mesh,
}

/// A car made on any thread: `dress` puts it on the game's model once its pictures, by name, are on
/// the card.
pub(crate) struct Made {
    pub shape: Arc<Shape>,
    pub pictures: Vec<(String, Picture)>,
}

/// Is `file` a mail car or a passenger car of the game's first or second model? Only those are ours.
pub(crate) fn is_mail(file: &str) -> Option<bool> {
    match crate::assets::stem(file).to_ascii_lowercase().as_str() {
        "passenger_car_v1" | "passenger_car_v2" => Some(false),
        "mail_car_v1" | "mail_car_v2" => Some(true),
        _ => None,
    }
}

/// Is `file` a freight car of the game that ours take the place of?
fn is_freight(file: &str) -> bool {
    is_first_freight(file) || crate::shown::kind(file).is_some()
}

/// Has it one of ours from before 1900?
fn is_first_freight(file: &str) -> bool {
    crate::freight::load(file).is_some() || crate::early_flat::load(file).is_some() || crate::early_stock::load(file).is_some()
}

/// Is the car `file` as the game came with it? One of a mod or a map is left alone, also where it
/// changes only the shape or the paint. Other wheels do not matter: ours have none of their own.
pub fn is_stock(assets: &crate::assets::Assets, file: &str) -> bool {
    if is_mail(file).is_none() && !is_freight(file) {
        return true;
    }
    let Some(nif) = assets.kfm_nif(file).filter(|nif| assets.is_stock(file) && assets.is_stock(nif)) else { return false };
    let Ok(model) = crate::model::Model::load(assets, &nif) else { return false };
    let wheels = |t: &str| t.contains("wheel") || t.starts_with("2w_") || t.starts_with("4w_");
    let body = model.parts.iter().filter(|p| !p.texture.as_ref().is_some_and(|t| wheels(&t.to_ascii_lowercase())));
    body.flat_map(|p| [&p.texture, &p.normal_map, &p.spec_map, &p.env_mask]).flatten().all(|t| assets.is_stock(t))
}

/// The car that takes the place of the game's `file`. If its shape is `known`, only its colour is
/// painted.
pub(crate) fn make(size: Size, file: &str, known: Option<Arc<Shape>>) -> Option<Made> {
    if size.family.is_freight() && size.family.is_first() {
        let top = FIRST_ROOFS[usize::from(size.height)] / SCALE;
        let european = size.family == Family::EuropeFreight;
        if let Some(load) = crate::early_stock::load(file) {
            return Some(crate::early_stock::make(size, file, load, top, european));
        }
        return crate::early_shown::make(size, file, top, european).or_else(|| crate::freight::make_first(size, file, top, european));
    }
    if size.family == Family::FourWheels {
        return Some(crate::early_stock::make(size, file, crate::early_stock::load(file)?, crate::cattle_van::LATER, true));
    }
    if size.family.is_freight() {
        if crate::shown::kind(file).is_some() {
            return crate::shown::make(size, file, size.family == Family::LateFreight);
        }
        return crate::freight::make(size, file, size.family == Family::OldFreight);
    }
    if size.family.is_first() {
        return first_coach(size, file, known);
    }
    let mail = is_mail(file)?;
    let (long, raise, paint) = (size.len / SCALE, size.family.raise(size.height), size.coat(file));
    let second = match (size.family, mail) {
        (Family::EarlyEurope, _) => crate::early_coach::trim(paint),
        (Family::LateEurope, _) => crate::late_coach::trim(paint),
        (Family::Wood, false) => crate::wood_car::gold(paint),
        (Family::Wood | Family::Heavy, true) => crate::wood_car::light(paint),
        _ => crate::heavy_coach::trim(paint),
    };
    let diff = format!("{}|diff", size.key(file));
    if let Some(shape) = known.filter(|s| s.layers.is_some()) {
        let picture = shape.layers.as_ref().map(|l| l.colour(paint, second));
        return Some(Made { shape, pictures: picture.map(|p| (diff, p)).into_iter().collect() });
    }
    let car = crate::bake::kept(&size.shape(file), || match (size.family, mail) {
        (Family::Silver, _) => crate::streamliner::build(mail, long, raise, size.has_board()),
        (Family::EarlyEurope, _) => crate::early_coach::build(long, raise, mail),
        (Family::LateEurope, _) => crate::late_coach::build(long, raise, mail),
        (Family::Wood, false) => crate::wood_coach::build(long, raise),
        (Family::Wood, true) => crate::wood_mail::build(long, raise),
        (_, true) => crate::heavy_mail::build(long, raise.by()),
        _ => crate::heavy_coach::build(long, raise.by()),
    });
    // the car, its glass, and of a mail car its doors when they are shut and the glass without theirs
    let mut meshes = car.meshes.into_iter();
    let [shell, windows] = std::array::from_fn(|_| meshes.next().unwrap_or_default());
    let doors = meshes.next().filter(|m| !m.triangles.is_empty()).map(|m| [m, Mesh::default()]);
    let dark = meshes.next().unwrap_or_else(|| windows.clone());
    let name = |map: &str| format!("{}|{map}", size.shape(file));
    let layers = car.baked.layers;
    let glass = [name("empty"), name("full")].into_iter().zip(car.more);
    let mut pictures = vec![
        (diff, layers.colour(paint, second)),
        (name("nrml"), car.baked.normal),
        (name("spec"), car.baked.shine),
        (name("emsk"), car.baked.mirror),
        (name("flat"), dot([128, 128, 255, 255])),
        (name("shine"), dot(grey(GLASS_SHINE))),
        (name("mirror"), dot(grey(GLASS_MIRROR))),
    ];
    pictures.extend(glass);
    let painted = Painted { doors, dark };
    let shape = Shape { shell, windows, load: None, painted, layers: Some(layers), gear: None };
    Some(Made { shape: Arc::new(shape), pictures })
}

/// One of the first coaches and mail cars.
fn first_coach(size: Size, file: &str, known: Option<Arc<Shape>>) -> Option<Made> {
    use crate::early_model::{Gear, Kind, build, places};
    let diff = format!("{}|diff", size.key(file));
    let trim = crate::heavy_coach::trim(size.paint);
    if let Some(shape) = known.filter(|s| s.layers.is_some()) {
        let picture = shape.layers.as_ref().map(|l| l.colour(size.paint, trim));
        return Some(Made { shape, pictures: picture.map(|p| (diff, p)).into_iter().collect() });
    }
    let mail = is_mail(file)?;
    let kind = match (size.family, mail) {
        (Family::FirstAmerica, false) => Kind::Coach,
        (Family::FirstAmerica, true) => Kind::Baggage,
        (Family::FirstEurope, false) => Kind::Curved,
        (Family::FirstEurope, true) => Kind::CurvedMail,
        (_, false) => Kind::Plain,
        (_, true) => Kind::PlainMail,
    };
    let (long, top) = (size.len / SCALE, size.roof() / SCALE);
    let later = size.family == Family::WoodEurope;
    let make = || if later { crate::euro_wood::build(mail, long, top) } else { build(kind, long, top) };
    let car = crate::bake::kept(&size.shape(file), make);
    let mut meshes = car.meshes.into_iter();
    let [shell, frame, wheels, leaves, windows] = std::array::from_fn(|_| meshes.next().unwrap_or_default());
    // (the later ones have other glass where the doors stand open, and a room behind these)
    let dark = meshes.next().unwrap_or_else(|| windows.clone());
    let places = if later { crate::euro_wood::places(mail, long, top) } else { places(kind, long, top) };
    let name = |map: &str| format!("{}|{map}", size.shape(file));
    let layers = car.baked.layers;
    let mut pictures = vec![
        (diff, layers.colour(size.paint, trim)),
        (name("nrml"), car.baked.normal),
        (name("spec"), car.baked.shine),
        (name("emsk"), car.baked.mirror),
        (name("flat"), dot([128, 128, 255, 255])),
        (name("shine"), dot(grey(GLASS_SHINE))),
        (name("mirror"), dot(grey(GLASS_MIRROR))),
    ];
    pictures.extend([name("empty"), name("full")].into_iter().zip(car.more));
    let doors = (!places.doors.is_empty()).then(|| {
        pictures.extend([(name("room"), room()), (name("matt"), dot(grey(0)))]);
        [leaves, if later { Mesh::default() } else { doorways(&places.doors, places.wall) }]
    });
    let gear = Gear { wheels, at: places.axles, frame };
    let painted = Painted { doors, dark };
    let shape = Shape { shell, windows, load: None, painted, layers: Some(layers), gear: Some(gear) };
    Some(Made { shape: Arc::new(shape), pictures })
}

/// What is seen in place of open doors in a wall `out` from the middle.
pub(crate) fn doorways(doors: &[Area], out: f32) -> Mesh {
    let mut m = Mesh::default();
    for &[[x0, x1], [z0, z1]] in doors {
        for s in [-1.0, 1.0] {
            let points = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)].map(|(x, z)| macroquad::math::vec3(x, s * out, z));
            m.face(&points, macroquad::math::Vec3::Y * s, |p| [(p.x - x0) / (x1 - x0), (z1 - p.z) / (z1 - z0)]);
        }
    }
    m
}

/// Put a car's own wheels in the place of the game's: `was` is the part of these.
pub(crate) fn roll(was: &SubMesh, m: &crate::model::Model, world: &[Xf], size: Size, gear: &crate::early_model::Gear) -> [SubMesh; 2] {
    let centre = size.centre();
    let turns: Vec<usize> = (0..m.nodes.len()).filter(|&n| m.nodes[n].name.starts_with("b_wheel")).collect();
    // what does not turn stands as the wheels do, without the sway of the body
    let still = m.nodes.iter().position(|n| n.name == "WHEEL_Layer").unwrap_or(was.node);
    let mut frame = was.clone();
    put(&mut frame, &gear.frame, world, still, centre, "", 1.0);
    // (`wheels` has moved those of the game, ours are made for the length)
    frame.spread.clear();
    let mut wheels = was.clone();
    put(&mut wheels, &gear.wheels, world, still, 0.0, "", 1.0);
    let one = wheels.clone();
    // bigger ones than the game's turn higher over the rails
    let (low, high) = one.positions.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[2]), b.max(p[2])));
    let axle = turns.first().map_or(0.0, |&n| world[n].trans[2]);
    let lift = Some((low + high) * 0.5 - axle).filter(|by| by.abs() > 0.5).unwrap_or(0.0);
    let (mut bones, mut weights, mut spread) = (Vec::new(), Vec::new(), Vec::new());
    for all in [&mut wheels.positions, &mut wheels.normals, &mut wheels.rest, &mut wheels.rest_normals] {
        all.clear();
    }
    wheels.uvs.clear();
    wheels.triangles.clear();
    for (k, x) in gear.at.iter().enumerate() {
        // the nearest of the game's axles turns it
        let to = centre + x * SCALE;
        let off = |n: &usize| (world[*n].trans[1] - to).abs();
        let Some(node) = turns.iter().copied().min_by(|a, b| off(a).total_cmp(&off(b))) else { continue };
        let (y, back) = (world[node].trans[1], world[node].back());
        let base = wheels.positions.len() as u32;
        for (p, n) in one.positions.iter().zip(&one.normals) {
            wheels.positions.push([p[0], p[1] + to, p[2]]);
            wheels.normals.push(*n);
            wheels.rest.push(back.apply([p[0], p[1] + y, p[2] - lift]));
            wheels.rest_normals.push(back.apply_dir(*n));
            weights.push(vec![(k as u16, 1.0)]);
        }
        wheels.uvs.extend(&one.uvs);
        wheels.triangles.extend(one.triangles.iter().map(|t| t.map(|i| i + base)));
        bones.push((node, Xf::ID));
        spread.push(to - y);
    }
    wheels.colors = vec![[1.0; 4]; wheels.positions.len()];
    wheels.raw_colors.clone_from(&wheels.colors);
    let own = (lift != 0.0).then(|| crate::model::Own::off(still, world[still].back().apply_dir([0.0, 0.0, lift])));
    wheels.binding = Binding::Skin(bones, weights, own);
    wheels.spread = spread;
    [frame, wheels]
}

pub(crate) fn grey(v: u8) -> [u8; 4] {
    [v, v, v, 255]
}

/// What the glass of a car gives back of the light.
const GLASS_SHINE: u8 = 60;
const GLASS_MIRROR: u8 = 50;

/// A dark room: the far wall with its boards, the floor, the ceiling and both ends.
pub(crate) fn room() -> Picture {
    const N: usize = 128;
    let at = |k: usize| (k as f32 + 0.5) / N as f32;
    let texel = |k: usize| {
        let (x, y) = (at(k % N), at(k / N));
        // how far in: the far wall takes the middle of the picture
        let [ends, over, under] = [(x.min(1.0 - x)) / 0.2, y / 0.1, (1.0 - y) / 0.17];
        let deep = ends.min(over).min(under).min(1.0);
        let board = ((x - 0.2) * 14.0).rem_euclid(1.0) < 0.1;
        let base = if deep >= 1.0 {
            [50.0, 45.0, 39.0].map(|c| if board { c * 0.72 } else { c * (1.1 - 0.35 * (1.0 - y)) })
        } else if under <= ends && under <= over {
            [104.0, 82.0, 60.0].map(|c| c * (1.0 - 0.45 * deep))
        } else {
            [30.0, 28.0, 26.0].map(|c| c * (0.8 + 0.3 * deep))
        };
        [base[0] as u8, base[1] as u8, base[2] as u8, 255]
    };
    Picture::Plain([N, N], (0..N * N).flat_map(texel).collect())
}

/// After so many cars of a train the same people come again.
const TURNS: u8 = 3;

/// The same windows, but each shows what the one `by` places on did: those alike on one side trade
/// their places on the picture.
fn moved(windows: &Mesh, by: usize) -> Mesh {
    let mut m = windows.clone();
    // the corners of each pane follow each other
    let mut panes: Vec<Range<usize>> = Vec::new();
    for t in &windows.triangles {
        let (low, high) = (t[0].min(t[1]).min(t[2]) as usize, t[0].max(t[1]).max(t[2]) as usize + 1);
        match panes.last_mut() {
            Some(p) if low < p.end && high > p.start => *p = p.start.min(low)..p.end.max(high),
            _ => panes.push(low..high),
        }
    }
    let mut alike = std::collections::BTreeMap::<Vec<i32>, Vec<Range<usize>>>::new();
    for p in panes.into_iter().filter(|p| windows.normals[p.start][1].abs() > 0.9) {
        // its side, shape and height, and the shape of its place on the picture
        let (at, uv) = (windows.positions[p.start], windows.uvs[p.start]);
        let corner = |i: usize| {
            let (v, on) = (windows.positions[i], windows.uvs[i]);
            [v[0] - at[0], v[1], v[2], (on[0] - uv[0]) * 512.0, (on[1] - uv[1]) * 512.0].map(|v| (v * 8.0).round() as i32)
        };
        alike.entry(p.clone().flat_map(corner).collect()).or_default().push(p);
    }
    for mut row in alike.into_values() {
        row.sort_by(|a, b| windows.positions[a.start][0].total_cmp(&windows.positions[b.start][0]));
        for (k, to) in row.iter().enumerate() {
            let from = &row[(k + by) % row.len()];
            m.uvs[to.clone()].copy_from_slice(&windows.uvs[from.clone()]);
        }
    }
    m
}

/// Put one of ours on the game's model of `file`.
pub(crate) fn dress(body: &mut crate::actors::Body, size: Size, by: [f32; 2], file: &str, made: &Shape) {
    clothe(body, size, by, file, made);
    crate::trucks::onto_the_rails(&mut body.model);
    if size.family != Family::Silver {
        crate::trucks::soil(&mut body.model);
    }
    body.trucks = crate::trucks::part(&mut body.model);
    // the game has those of its coach and of its mail car in other places
    if body.trucks.len() == 2 && !size.family.is_freight() && !size.family.is_first() {
        let pin = if size.family == Family::Silver { crate::streamliner::PIN } else { crate::coach_gear::PIN };
        crate::trucks::part_by(&mut body.model, &mut body.trucks, size.centre(), size.len * 0.5 - pin * SCALE);
    }
}

/// Only the shell and glass get new geometry. Leave the loading props and their textures alone.
fn clothe(body: &mut crate::actors::Body, size: Size, by: [f32; 2], file: &str, made: &Shape) {
    let m = &mut body.model;
    if size.family.is_freight() {
        for p in m.parts.iter_mut().filter(|p| !crate::freight::is_body(p)) {
            wheels(p, by);
        }
        if size.family.is_first() && crate::early_flat::load(file).is_some() {
            crate::early_shown::dress(body, size, file, made);
        } else if made.gear.is_some() && crate::early_stock::load(file).is_some() {
            crate::early_stock::dress(body, size, file, made, size.family != Family::FirstFreight);
        } else if crate::shown::kind(file).is_some() {
            crate::shown::dress(body, size, file, made);
        } else {
            if crate::early_stock::load(file).is_some() {
                let door = crate::boxcar::Boxcar::wide(size.family != Family::OldFreight);
                crate::doors::slide(body, -(door * 2.0 + 1.0) * SCALE);
            }
            crate::freight::dress(&mut body.model, size, file, made);
        }
        body.nif = size.key(file);
        return;
    }
    let Some(mail) = is_mail(file) else { return };
    let world = m.worlds(&m.rest_locals());
    let centre = size.centre();
    let name = size.key(file);
    let shape = size.shape(file);
    let [normal, spec, mask] = ["nrml", "spec", "emsk"].map(|map| format!("{shape}|{map}"));
    let diff = format!("{name}|diff");
    let Shape { shell, windows, painted, .. } = made;
    // the game's cars sway on this node
    let sways = m.nodes.iter().position(|n| n.name == "b_base");
    // The glass of an empty car is always there. That of a full one lies on it and shows with the load.
    let mut dark = Some(&painted.dark);
    let (mut leaves, inside) = painted.doors.as_ref().map(|[a, b]| (a, b)).unzip();
    // (a baked car has rooms of its own behind its doors)
    let mut inside = inside.filter(|m| !m.triangles.is_empty());
    let (mut shell, mut windows) = (Some(shell), Some(windows));
    let mut more = Vec::new();
    let door = m.nodes.iter().position(|n| n.name == "b_bone_01");
    let has_door = |p: &&SubMesh| matches!(&p.binding, Binding::Skin(bones, ..) if bones.iter().any(|b| Some(b.0) == door));
    let slides = m.parts.iter().find(has_door).filter(|_| size.family == Family::FirstAmerica).cloned();
    let is_wheel = |p: &&SubMesh| p.texture.as_deref().is_some_and(|t| t.contains("wheel") || t.starts_with("2w_"));
    let own = made.gear.as_ref().zip(m.parts.iter().find(is_wheel)).map(|(gear, was)| roll(was, m, &world, size, gear));
    for (k, p) in m.parts.iter_mut().enumerate() {
        let tex = p.texture.as_deref().unwrap_or_default().to_ascii_lowercase();
        // (the first mail car: "2w_arch_1850")
        if tex.contains("wheel") || tex.starts_with("2w_") {
            if made.gear.is_some() {
                p.triangles.clear();
            } else {
                wheels(p, by);
            }
            continue;
        }
        // The sides and the row of windows span both bogies. A crate or a person does not.
        let spans = p.positions.iter().any(|v| v[1] < -50.0) && p.positions.iter().any(|v| v[1] > 50.0);
        // The lit glass of the game's cars has no light from outside.
        let window = tex.contains("window") || tex.contains("glass") || p.surface.plain.is_some();
        let load = p.normal_map.is_some();
        if !spans && !window && !load {
            continue;
        }
        let bone = sways.unwrap_or(p.node);
        let maps = |p: &mut SubMesh| {
            p.normal_map = Some(normal.clone());
            p.spec_map = Some(spec.clone());
            p.env_mask = Some(mask.clone());
        };
        if !window && let Some(mesh) = shell.take() {
            put(p, mesh, &world, bone, centre, &diff, 1.0);
            maps(p);
            for (mesh, texture, shine) in [(inside.take(), "room", "matt"), (dark.take(), "empty", "shine")] {
                let Some(mesh) = mesh.filter(|m| !m.triangles.is_empty()) else { continue };
                let mut pane = p.clone();
                put(&mut pane, mesh, &world, bone, centre, &format!("{shape}|{texture}"), 1.0);
                pane.normal_map = Some(format!("{shape}|flat"));
                pane.spec_map = Some(format!("{shape}|{shine}"));
                pane.env_mask = Some(format!("{shape}|{}", if shine == "matt" { shine } else { "mirror" }));
                more.push((k + 1, pane));
            }
        } else if !window && mail && tex.contains("mail") && p.normal_map.is_some() {
            // The game's doors and load, which an empty car does not show.
            if let Some(mesh) = leaves.take() {
                if let Some(slides) = &slides {
                    // the game opens the door of its first mail car: ours goes with it
                    *p = slides.clone();
                    put(p, mesh, &world, bone, centre, &diff, 1.0);
                    crate::freight::hang(p, slides, &world, [door; 2], |_| 0.0);
                } else {
                    put(p, mesh, &world, bone, centre, &diff, 1.0);
                }
                maps(p);
            } else {
                p.triangles.clear();
            }
        } else if let Some(mesh) = windows.take() {
            // the same glass with the people elsewhere in the cars behind
            for turn in 1..TURNS {
                let mut other = p.clone();
                put(&mut other, &moved(mesh, usize::from(turn) * 2), &world, bone, centre, &format!("{shape}|full"), 1.0);
                other.surface.turn = Some([turn, TURNS]);
                more.push((k + 1, other));
            }
            put(p, mesh, &world, bone, centre, &format!("{shape}|full"), 1.0);
            p.surface.turn = Some([0, TURNS]);
        }
    }
    // (the dark glass before the lit one, which is drawn over it)
    more.sort_by_key(|m| std::cmp::Reverse(m.0));
    for (k, pane) in more {
        m.parts.insert(k, pane);
    }
    for mut p in own.into_iter().flatten() {
        p.texture = Some(diff.clone());
        (p.normal_map, p.spec_map, p.env_mask) = (Some(normal.clone()), Some(spec.clone()), Some(mask.clone()));
        m.parts.insert(0, p);
    }
    if size.family.is_first() {
        m.min = [-45.0, size.back - 1.0, -1.0];
        m.max = [45.0, size.back + size.len + 1.0, size.roof() + 12.0];
        body.nif = name;
        return;
    }
    m.min = [-42.0, size.back, -0.3];
    m.max = [42.0, size.back + size.len, 109.0 + size.family.raise(size.height).by() * SCALE];
    body.nif = name;
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::math::Vec3;

    fn replace(body: &mut crate::actors::Body, size: Size, by: [f32; 2], mut upload: impl FnMut(String, [usize; 2], Vec<u8>)) {
        let file = body.nif.clone();
        let made = make(size, &file, None).unwrap();
        dress(body, size, by, &file, &made.shape);
        for (name, p) in made.pictures {
            match p {
                Picture::Plain(size, pixels) => upload(name, size, pixels),
                Picture::Packed(file) => {
                    let first = crate::dds::levels(&file).unwrap().swap_remove(0);
                    upload(name, [first.width, first.height], first.pixels);
                }
            }
        }
    }
    use crate::model::{Model, Node, Plain, Surface};

    #[test]
    fn the_bogies_follow_the_hookups_after_the_wheels_turn() {
        let mut hooks = Couplings { front: 103.0, back: -108.0, pivots: [57.0, -62.0] };
        let silver = Size { family: Family::Silver, paint: Family::Silver.paint(), len: 0.0, back: 0.0, height: LOW };
        let short = Size { len: 211.0, back: -108.0, ..silver };
        let long = Size { len: LONG, back: -150.0, ..silver };
        assert_ne!(short.key("car"), long.key("car"));
        assert_eq!(short.fit(&mut hooks), [0.0; 2]);
        let by = long.fit(&mut hooks);
        assert_eq!((hooks.length(), hooks.back, hooks.pivots), (300.0, -150.0, [104.0, -104.0]));
        let mut p = part("Wheels", 60.0);
        p.binding = Binding::Skin(vec![(0, Xf::ID)], vec![vec![(0, 1.0)]; 2], None);
        wheels(&mut p, by);
        let turn = Xf { rot: [[1., 0., 0.], [0., 0., -1.], [0., 1., 0.]], ..Xf::ID };
        let m = Model { name: String::new(), nodes: vec![], parts: vec![p], min: [0.; 3], max: [0.; 3] };
        assert_eq!(m.shape(0, &[turn]).0, [[0., -42., -60.], [0., 47., 60.]]);
    }

    fn part(texture: &str, half: f32) -> SubMesh {
        let positions = vec![[0., -half, 0.], [0., half, 0.]];
        SubMesh {
            rest: positions.clone(),
            positions,
            normals: vec![],
            rest_normals: vec![],
            uvs: vec![],
            colors: vec![],
            raw_colors: vec![],
            triangles: vec![],
            texture: Some(texture.into()),
            normal_map: None,
            spec_map: None,
            env_mask: None,
            env_map: None,
            surface: Surface::default(),
            slides: Default::default(),
            material: vec![0],
            picture: vec![0],
            path: vec![],
            binding: Binding::Rigid(0),
            spread: vec![],
            node: 0,
        }
    }

    #[test]
    fn both_lengths_keep_the_loading_props_and_window_material() {
        let glass = Plain { glow: [0.6; 3], own: [1.; 3], sun: [0.; 3], fixed: true };
        let draw = |kind: &str, len| {
            let node = Node { name: String::new(), first: true, block: 0, parent: None, local: Xf::ID, ground: None };
            let mut parts = vec![part("Shell", 100.), part("Cargo", 10.), part("Windows", 80.)];
            parts[2].surface.plain = Some(glass);
            let model = Model { name: String::new(), parts, nodes: vec![node], min: [0.; 3], max: [0.; 3] };
            let mut body =
                crate::actors::Body { model, nif: format!("{kind}_Car_v2.nif"), acts: vec![], passes: Default::default(), trucks: vec![] };
            replace(
                &mut body,
                Size { family: Family::Silver, paint: Family::Silver.paint(), len, back: -len * 0.5, height: LOW },
                [0.; 2],
                |name, _, pixels| {
                    if name.ends_with("|nrml") {
                        let (pixels, _) = pixels.as_chunks::<4>();
                        assert!(
                            pixels.iter().any(|p| p[3] == 0) && pixels.iter().any(|p| p[3] == 255),
                            "the stripe takes the train's colour"
                        );
                    }
                },
            );
            let parts = &body.model.parts;
            // the shell, the dark glass of an empty car, the load and the lit glass
            assert_eq!(parts[1].surface.plain, None);
            if kind == "Mail" {
                assert!(parts[1].triangles.len() < parts[3].triangles.len(), "no glass where the doors stand open");
            } else {
                assert_eq!(parts[1].positions, parts[3].positions);
            }
            assert!(parts[1].texture.as_ref().unwrap().ends_with("|empty") && parts[3].texture.as_ref().unwrap().ends_with("|full"));
            assert_eq!(parts[2].texture.as_deref(), Some("Cargo"));
            assert_eq!(parts[2].positions.len(), 2);
            assert_eq!((parts[3].surface.plain, &parts[3].material), (Some(glass), &vec![0]));
            let extent = |k: usize| parts[0].positions.iter().map(|v| v[k].abs()).fold(0.0, f32::max);
            assert!((extent(1) * 2.0 - len).abs() < 0.001);
            (extent(0), extent(2), parts[3].positions.len())
        };
        for kind in ["Passenger", "Mail"] {
            let (w, h, short) = draw(kind, 211.0);
            let (width, height, long) = draw(kind, LONG);
            assert_eq!((w, h), (width, height));
            assert!(short < long);
        }
    }

    #[test]
    fn people_trade_their_windows_in_the_cars_behind() {
        let mut m = Mesh::default();
        let mut pane = |x: f32, s: f32, wide: f32, k: usize| {
            let points = [(0.0, 0.0), (wide, 0.0), (wide, 9.0), (0.0, 9.0)].map(|(a, z)| Vec3::new(x + a, s * 18.0, 25.0 + z));
            m.face(&points, Vec3::Y * s, |p| [(k as f32 + (p.x - x) / wide) / 8.0, (p.z - 25.0) / 9.0]);
        };
        for k in 0..4 {
            pane(k as f32 * 10.0, 1.0, 6.0, k);
            pane(k as f32 * 10.0, -1.0, 6.0, 3 - k);
        }
        // a door has another picture and keeps it
        pane(50.0, 1.0, 4.0, 7);
        let first = |m: &Mesh| m.uvs.iter().step_by(4).map(|uv| (uv[0] * 8.0) as i32).collect::<Vec<_>>();
        assert_eq!(first(&m), [0, 3, 1, 2, 2, 1, 3, 0, 7]);
        assert_eq!(first(&moved(&m, 1)), [1, 2, 2, 1, 3, 0, 0, 3, 7]);
        let two = moved(&m, 2);
        assert_eq!((first(&two), &two.positions), (vec![2, 1, 3, 0, 0, 3, 1, 2, 7], &m.positions));
    }

    #[test]
    fn a_style_names_its_family() {
        for f in Family::ALL {
            assert_eq!(Family::named(f.style()), Some(f));
        }
        for other in ["", "_v1", "_v2", "_TGV"] {
            assert_eq!(Family::named(other), None);
        }
    }

    #[test]
    fn painted_cars_fit_their_length_and_have_dark_glass_under_the_lit() {
        let lit = Plain { glow: [0.; 3], own: [1.; 3], sun: [0.; 3], fixed: false };
        for family in [Family::Heavy, Family::EarlyEurope, Family::LateEurope, Family::Wood] {
            let short = if family == Family::Wood { 177. } else { 211. };
            for (kind, len) in [("Passenger", short), ("Passenger", LONG), ("Mail", short), ("Mail", LONG)] {
                let node = |name: &str, parent| Node { name: name.into(), first: true, block: 0, parent, local: Xf::ID, ground: None };
                let mail = kind == "Mail";
                let mut parts = vec![part("Wheels", 100.), part("Shell", 100.), part("Windows", 80.)];
                parts[2].surface.plain = Some(lit);
                (parts[1].node, parts[2].node) = (1, 2);
                if mail {
                    let mut doors = part("Mail_doors", 70.);
                    (doors.node, doors.normal_map) = (2, Some(String::new()));
                    parts.insert(2, doors);
                }
                let nodes = vec![node("Root", None), node("b_base", Some(0)), node("full_p", Some(1))];
                let model = Model { name: String::new(), parts, nodes, min: [0.; 3], max: [0.; 3] };
                let mut body = crate::actors::Body {
                    model,
                    nif: format!("{kind}_Car_v2.nif"),
                    acts: vec![],
                    passes: Default::default(),
                    trucks: vec![],
                };
                let size = Size { family, paint: family.paint(), len, back: -len * 0.5, height: LOW };
                let mut pictures = std::collections::HashMap::new();
                replace(&mut body, size, [0.; 2], |name, [w, h], pixels| {
                    assert_eq!(pixels.len(), w * h * 4);
                    pictures.insert(name, pixels);
                });
                body.model.parts.retain(|p| p.surface.turn.is_none_or(|t| t[0] == 0));
                // (a baked car has its rooms in its shell)
                let (shell, dark, full, more) = match &body.model.parts[..] {
                    [_, shell, dark, full] if !mail => (shell, dark, full, vec![]),
                    [_, shell, dark, doors, full] if mail => (shell, dark, full, vec![doors]),
                    [_, shell, dark, room, doors, full] if mail => (shell, dark, full, vec![doors, room]),
                    all => panic!("{} parts", all.len()),
                };
                if let [doors, ref room @ ..] = more[..] {
                    // the doors come and go with the load, the room behind them stays
                    assert!(doors.node == 2 && !doors.triangles.is_empty() && room.iter().all(|r| r.node == 1));
                    let out = |p: &SubMesh| p.positions.iter().map(|v| v[0].abs()).fold(0.0, f32::max);
                    assert!(room.iter().all(|r| out(r) < out(doors)));
                    let glass = family != Family::EarlyEurope;
                    assert_eq!(dark.triangles.len() < full.triangles.len(), glass, "no glass where the doors stand open");
                }
                // the shell's node is always seen, that of the lit glass goes with the load
                assert_eq!((shell.node, dark.node, full.node), (1, 1, 2));
                assert_eq!((dark.surface.plain, full.surface.plain), (None, Some(lit)));
                assert_eq!(dark.positions, full.positions);
                for p in [shell, dark, full].into_iter().chain(more) {
                    assert!(matches!(p.binding, Binding::Rigid(1)));
                    for name in [&p.texture, &p.normal_map, &p.spec_map, &p.env_mask].into_iter().flatten() {
                        assert!(pictures.contains_key(name), "{name}");
                    }
                }
                let bright = |p: &SubMesh| pictures[p.texture.as_ref().unwrap()].iter().map(|&c| u64::from(c)).sum::<u64>();
                assert!(bright(full) > bright(dark));
                let extent = |k: usize| {
                    let all = || [shell, full].into_iter().flat_map(|p| p.positions.iter().map(move |v| v[k]));
                    (all().fold(f32::MAX, f32::min), all().fold(f32::MIN, f32::max))
                };
                let (back, front) = extent(1);
                assert!((back + len * 0.5).abs() < 0.5 && (front - len * 0.5).abs() < 0.5, "{family:?} {kind} {back} {front}");
                let ((left, right), (low, high)) = (extent(0), extent(2));
                assert!(left > -43. && right < 43. && low > 5. && (95.0..109.0).contains(&high), "{family:?} {left} {right} {low} {high}");
            }
        }
    }

    const COACHES: [Family; 5] = [Family::Silver, Family::Heavy, Family::EarlyEurope, Family::LateEurope, Family::Wood];

    /// Each is baked once for all there is to see on it. (The drawings are closed before `bake` leaves out
    /// what nobody sees: the files of the cars look at that.)
    #[test]
    fn a_car_has_its_height_and_the_same_windows_at_each() {
        for family in COACHES {
            for file in ["Passenger_Car_v2.kfm", "Mail_Car_v2.kfm"] {
                for len in [if family == Family::Wood { 177. } else { 211. }, LONG] {
                    let mut lowest: Option<(f32, Vec<[f32; 4]>)> = None;
                    for height in LOW..=TOP {
                        let at = format!("{family:?} {file} {len} {height}");
                        let size = Size { family, paint: family.paint(), len, back: -len * 0.5, height };
                        let shape = make(size, file, None).unwrap().shape;
                        well_made(&shape, &at);
                        let top = shape.shell.positions.iter().map(|p| p[2]).fold(0.0, f32::max);
                        let panes = sizes(&shape.windows);
                        let (low, least) = lowest.get_or_insert_with(|| (top, panes.clone()));
                        roof(family, height, top - *low, &at);
                        windows(family, file, height, &panes, least, &at);
                    }
                }
            }
        }
    }

    /// All parts lie on the pictures, no face is turned in, and the car is whole from end to end.
    fn well_made(shape: &Shape, at: &str) {
        let doors = shape.painted.doors.iter().map(|d| &d[0]);
        for m in [&shape.shell, &shape.windows, &shape.painted.dark].into_iter().chain(doors) {
            assert!(!m.triangles.is_empty() && m.positions.len() == m.normals.len() && m.positions.len() == m.uvs.len(), "{at}");
            assert!(m.uvs.iter().flatten().all(|v| (0.0..=1.0).contains(v)), "{at}: beside the picture");
            for t in &m.triangles {
                let p = t.map(|i| Vec3::from(m.positions[i as usize]));
                let face = (p[1] - p[0]).cross(p[2] - p[0]);
                if face.length() > 0.001 {
                    assert!(t.iter().all(|&i| face.dot(Vec3::from(m.normals[i as usize])) > 0.0), "{at}: a face turned in");
                }
            }
        }
        // nobody sees through it from the side but where doors stand open: a line across meets the wall
        let shell = &shape.shell;
        let half = shell.positions.iter().map(|p| p[0]).fold(0.0, f32::max);
        for k in 0..40 {
            let (x, z) = ((k as f32 + 0.5) / 40.0 * half * 1.4 - half * 0.7, 17.03);
            for side in [-1.0, 1.0] {
                let meets = |m: &Mesh| {
                    m.triangles.iter().any(|t| {
                        let p = t.map(|i| m.positions[i as usize]);
                        let on = |a: usize, b: usize| (p[b][0] - p[a][0]) * (z - p[a][2]) - (p[b][2] - p[a][2]) * (x - p[a][0]);
                        let s = [on(0, 1), on(1, 2), on(2, 0)];
                        m.normals[t[0] as usize][1] * side > 0.0 && (s.iter().all(|v| *v >= 0.0) || s.iter().all(|v| *v <= 0.0))
                    })
                };
                assert!(meets(shell) || shape.painted.doors.iter().any(|d| meets(&d[0])), "{at}: a hole at {x}");
            }
        }
    }

    /// `more`: how much higher all of it is than the lowest.
    fn roof(family: Family, height: u8, more: f32, at: &str) {
        let raise = family.raise(height);
        assert!((more - raise.by()).abs() < 0.1, "{at}: {more} higher, not {}", raise.by());
        let named: f32 = [100.0, 106.0, 109.5, 113.0][usize::from(height)];
        // the roof, without what stands on it
        let crown = match family {
            Family::Silver => 47.4,
            Family::Heavy => 48.0,
            Family::EarlyEurope => 46.25,
            Family::LateEurope => 45.7,
            _ => 46.8,
        };
        let most = match family {
            Family::Heavy => 106.0f32,
            Family::Silver | Family::Wood => 109.5,
            _ => 113.0,
        };
        let top = raise.up(crown) * SCALE;
        assert!((top - named.min(most)).abs() < 3.3, "{at}: {top}");
    }

    fn windows(family: Family, file: &str, height: u8, panes: &[[f32; 4]], lowest: &[[f32; 4]], at: &str) {
        assert_eq!(panes.len(), lowest.len(), "{at}");
        let raise = family.raise(height);
        let (floor, eave, crown) = match family {
            Family::Silver => (12.0, 39.0, 47.4),
            Family::Heavy => (12.0, 37.8, 48.0),
            Family::EarlyEurope => (12.2, 38.4, 46.25),
            Family::LateEurope => (12.2, 38.6, 45.7),
            _ => (12.6, 36.6, 46.8),
        };
        for ([w, h, low, high], [w0, h0, ..]) in panes.iter().zip(lowest) {
            assert!((w - w0).abs() < 0.01 && (h - h0).abs() < 0.01, "{at}: a window of {w} by {h}, not {w0} by {h0}");
            // the windows of coaches; the rest are small ones of doors, mail cars and roofs
            if file.starts_with("Mail") || *w < 5.0 || *h < 5.0 {
                continue;
            }
            let body = raise.up(crown) - floor;
            let [share, under, over] = [*h, low - floor, raise.up(crown) - high].map(|v| v / body);
            assert!((0.55..1.12).contains(&(w / h)), "{at}: {w} by {h}");
            assert!((0.22..0.34).contains(&share), "{at}: windows take {share} of the height");
            assert!((0.28..0.42).contains(&under) && (0.29..0.47).contains(&over), "{at}: {under} under, {over} over");
            assert!(*high < raise.up(eave) - 0.8, "{at}");
        }
    }

    /// The windows of both sides: their width, height, and how far they are from the floor and roof.
    fn sizes(m: &Mesh) -> Vec<[f32; 4]> {
        let mut own: Vec<usize> = (0..m.positions.len()).collect();
        fn root(own: &[usize], mut i: usize) -> usize {
            while own[i] != i {
                i = own[i];
            }
            i
        }
        let mut first = std::collections::HashMap::new();
        for t in &m.triangles {
            let t = t.map(|i| *first.entry(m.positions[i as usize].map(|v| (v * 512.0).round() as i32)).or_insert(i as usize));
            let [a, b, c] = t.map(|i| root(&own, i));
            own[b] = a;
            let c = root(&own, c);
            own[c] = a;
        }
        let mut found = std::collections::BTreeMap::new();
        for (p, _) in m.positions.iter().zip(&m.normals).filter(|(_, n)| n[1].abs() > 0.9) {
            let i = first[&p.map(|v| (v * 512.0).round() as i32)];
            let e = found.entry(root(&own, i)).or_insert([f32::MAX, f32::MIN, f32::MAX, f32::MIN]);
            *e = [e[0].min(p[0]), e[1].max(p[0]), e[2].min(p[2]), e[3].max(p[2])];
        }
        found.into_values().map(|[x0, x1, z0, z1]| [x1 - x0, z1 - z0, z0, z1]).collect()
    }

    #[test]
    fn the_game_offers_each_height() {
        let mut used: Vec<_> = BEHIND.iter().map(|r| r.3).collect();
        used.sort_unstable();
        used.dedup();
        assert_eq!(used, [LOW, MEDIUM, HIGH, TOP]);
    }

    #[test]
    #[ignore = "needs the game"]
    fn the_game_has_every_engine_of_the_list_and_shows_the_lit_glass_with_the_load() {
        let dir = crate::world::install_dir();
        let engines = crate::world::engines(&dir).unwrap();
        for (model, came, ..) in BEHIND {
            let known = |e: &&crate::world::Engine| crate::assets::stem(&e.kfm).eq_ignore_ascii_case(model) && came.contains(&e.year);
            // the Class 40 has one of two names
            assert!(engines.iter().any(|e| known(&e)) || model.contains("Class4"), "{model}");
        }
        let class40 = engines.iter().find(|e| e.kfm.contains("Class4")).unwrap();
        assert_eq!(Family::behind(class40, 1955), Some(Family::LateEurope), "{}", class40.kfm);
        let mut old: Vec<_> =
            engines.iter().filter(|e| e.year >= 1896 && Family::behind(e, 2000).is_none()).map(|e| e.kfm.as_str()).collect();
        // (the Windows version has no 242 A1)
        old.retain(|kfm| *kfm != "4_8_4_242_A1.kfm");
        assert_eq!(old, ["TGV.kfm"]);

        let assets = crate::assets::Assets::open(&dir).unwrap();
        for file in ["Passenger_Car_v1.kfm", "Mail_Car_v1.kfm", "Passenger_Car_v2.kfm", "Mail_Car_v2.kfm"] {
            for family in [Family::Silver, Family::Heavy, Family::EarlyEurope, Family::LateEurope, Family::Wood] {
                let size = Size { family, paint: family.paint(), len: 211.5, back: -107.0, height: TOP };
                assert_eq!(size.fits(file), family == Family::Wood || file.ends_with("_v2.kfm"));
                if !size.fits(file) {
                    continue;
                }
                let mut body = crate::actors::Body::load(&assets, file, &crate::wagons::EVENTS).unwrap();
                replace(&mut body, Size { family, paint: family.paint(), len: 211.5, back: -107.0, height: TOP }, [0.; 2], |_, _, _| {});
                let at = |body: &crate::actors::Body, end: &str| {
                    body.model.parts.iter().position(|p| p.texture.as_ref().is_some_and(|t| t.ends_with(end))).unwrap()
                };
                let (shell, dark, full) = (at(&body, "|diff"), at(&body, "|empty"), at(&body, "|full"));
                assert!(dark < full);
                // standing and going, loaded and empty
                for (act, lit) in [(1, 1.0), (2, 0.0), (3, 1.0), (4, 0.0)] {
                    let pose = body.pose(&[(act, 0.02)]);
                    assert_eq!([shell, dark, full].map(|k| pose.0[k].solid), [1.0, 1.0, lit], "{file} {act}");
                }
            }
        }
    }

    #[test]
    fn the_wooden_cars_of_europe_have_rooms_behind_their_open_doors() {
        for (file, len, height) in [("Passenger_Car_v1.kfm", 180.2, LOW), ("Mail_Car_v1.kfm", 177.1, LOW), ("Mail_Car_v1.kfm", LONG, TOP)] {
            let size = Size { family: Family::WoodEurope, paint: Family::WoodEurope.paint(), len, back: -len * 0.5, height };
            assert!(size.fits(file) && size.painted());
            let made = make(size, file, None).unwrap();
            let (shape, painted) = (&made.shape, &made.shape.painted);
            let roof = shape.shell.positions.iter().filter(|p| p[1] == 0.0 || p[1].abs() > 15.0).map(|p| p[2]).fold(0.0, f32::max) * SCALE;
            assert!((roof - WOOD_ROOFS[usize::from(height)]).abs() < 14.0, "{file} {roof}");
            assert_eq!(shape.gear.as_ref().unwrap().at.len(), if len == LONG { 3 } else { 2 });
            // the glass of the double doors goes with them
            let panes = |m: &Mesh| m.triangles.len() / 2;
            let mail = is_mail(file) == Some(true);
            assert_eq!(painted.doors.is_some(), mail);
            assert_eq!(panes(&shape.windows) - panes(&painted.dark), if mail { 8 } else { 0 });
            // one sees through the car where the doors were
            if mail {
                let doors = crate::euro_wood::places(true, len / SCALE, size.roof() / SCALE).doors;
                assert_eq!(doors.len(), 2);
                for [[x0, x1], [z0, z1]] in doors {
                    let (x, z) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
                    let over = |t: &[u32; 3]| {
                        let p = t.map(|i| shape.shell.positions[i as usize]);
                        let side = |a: usize, b: usize| (p[b][0] - p[a][0]) * (z - p[a][2]) - (p[b][2] - p[a][2]) * (x - p[a][0]);
                        let s = [side(0, 1), side(1, 2), side(2, 0)];
                        s.iter().all(|v| *v > 0.01) || s.iter().all(|v| *v < -0.01)
                    };
                    assert!(!shape.shell.triangles.iter().any(over));
                }
            }
        }
    }

    #[test]
    fn wooden_coaches_are_red_and_mail_cars_brown_unless_a_colour_is_chosen() {
        let body = |style: &str| Some(crate::economy::Body { style: style.into(), len: 211.0, back: -108.0, height: LOW });
        let coats = |style: &str, cars| {
            let size = Size::of(&crate::economy::Car { body: body(style), ..crate::economy::Car::empty(0) }, cars).unwrap();
            ["Passenger_Car_v1.kfm", "Mail_Car_v1.kfm"].map(|file| size.coat(file))
        };
        assert_eq!(coats(WOOD, None), [car_paint::RED.rgb, car_paint::BROWN.rgb]);
        for (k, paint) in car_paint::ALL.iter().enumerate() {
            assert_eq!(coats(WOOD, Some(k as u8)), [paint.rgb; 2]);
        }
        assert_eq!(coats("_heavy", None), [car_paint::DARK_GREEN.rgb; 2]);
        assert_eq!(coats("_steel", None), [car_paint::SILVER.rgb; 2]);
        assert_eq!(coats("_steel", Some(1)), [car_paint::MAROON.rgb; 2]);
    }

    #[test]
    fn another_colour_paints_the_shell_alone() {
        for family in [Family::Silver, Family::Heavy, Family::EarlyEurope, Family::LateEurope, Family::Wood] {
            let size = Size { family, paint: car_paint::BROWN.rgb, len: 211.0, back: -108.0, height: LOW };
            let first = make(size, "Mail_Car_v2.kfm", None).unwrap();
            let again = make(size, "Mail_Car_v2.kfm", Some(first.shape.clone())).unwrap();
            assert!(Arc::ptr_eq(&first.shape, &again.shape));
            let [(name, picture)] = &again.pictures[..] else { panic!("one picture") };
            let same = first.pictures.iter().find(|p| p.0 == *name).unwrap();
            let pixels = |p: &Picture| match p {
                Picture::Plain(_, p) | Picture::Packed(p) => p.clone(),
            };
            assert!(pixels(&same.1) == pixels(picture), "{family:?}");
            // of all it has on the card only this is its colour's own
            let bytes = |p: &Picture| match p {
                Picture::Plain([w, h], _) => w * h * 16 / 3,
                Picture::Packed(file) => file.len(),
            };
            let all: usize = first.pictures.iter().map(|p| bytes(&p.1)).sum();
            assert!(all < 7_000_000 && bytes(&again.pictures[0].1) < 2_800_000, "{family:?} {all}");
        }
    }

    /// Without a colour it is made as it always was, and all colours share another car.
    #[test]
    fn only_a_silver_car_with_a_colour_has_a_letter_board() {
        let car = |cars| {
            let body = Some(crate::economy::Body { style: "_steel".into(), len: 211.0, back: -108.0, height: HIGH });
            Size::of(&crate::economy::Car { body, ..crate::economy::Car::empty(0) }, cars).unwrap()
        };
        let file = "Passenger_Car_v2.kfm";
        let [plain, red, blue] = [None, Some(1), Some(2)].map(car);
        assert!(plain.painted() && !plain.has_board() && red.has_board());
        // (a colour of a later version is none)
        assert_eq!(car(Some(200)), plain);
        assert_eq!(plain.shape(file), format!("{file}|_steel|211|-108|{HIGH}"));
        assert_eq!(red.shape(file), blue.shape(file));
        assert_ne!(red.key(file), blue.key(file));
        // the pictures of one are not taken for those of the other when its last train goes
        let more = red.shape(file).strip_prefix(&plain.shape(file)).unwrap().to_string();
        assert!(!more.is_empty() && !more.starts_with('|'));
    }

    #[test]
    fn baked_cars_take_less_of_the_card_than_the_others() {
        for (file, family) in [
            ("Passenger_Car_v2.kfm", Family::Heavy),
            ("Passenger_Car_v2.kfm", Family::EarlyEurope),
            ("Mail_Car_v2.kfm", Family::LateEurope),
            ("Mail_Car_v2.kfm", Family::Heavy),
            ("Passenger_Car_v1.kfm", Family::Wood),
            ("Mail_Car_v1.kfm", Family::Wood),
            ("Oil_Car_v2.kfm", Family::OldFreight),
            ("Food_Car_v2.kfm", Family::Freight),
            ("Coal_Car_v2.kfm", Family::Freight),
            ("Passenger_Car_v2.kfm", Family::Silver),
            ("Mail_Car_v2.kfm", Family::Silver),
        ] {
            let size = Size { family, paint: family.paint(), len: 211.0, back: -108.0, height: LOW };
            let made = make(size, file, None).unwrap();
            let bytes = |p: &Picture| if let Picture::Packed(f) = p { f.len() } else { 0 };
            // (a stripe in the railroad's colour doubles the relief)
            let most = if family == Family::Silver { 5_600_000 } else { 4_600_000 };
            let (own, all) = (bytes(&made.pictures[0].1), made.pictures.iter().map(|p| bytes(&p.1)).sum::<usize>());
            assert!(made.pictures[0].0.ends_with("|diff") && own < 1_500_000 && all < most, "{file}: {own} of {all}");
        }
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_car_of_a_mod_or_a_map_stays_as_it_is() {
        use crate::assets::Assets;
        let _modded = crate::files::Modded::game();
        let game = Assets::open(&crate::world::install_dir()).unwrap();
        let top = std::env::temp_dir().join(format!("smr-own-cars-{}", std::process::id()));
        let install = top.join("game");
        let put = |folder: &std::path::Path, name: &str| {
            std::fs::create_dir_all(folder).unwrap();
            std::fs::write(folder.join(name), game.read(name).unwrap()).unwrap();
        };
        let cars = ["Mail_Car_v2", "Coal_Car_v2", "Passenger_Car_v1"];
        for car in cars {
            put(&install.join("Assets"), &format!("{car}.kfm"));
            put(&install.join("Assets"), &format!("{car}.nif"));
        }
        let stock = |at: &std::path::Path| cars.map(|car| is_stock(&Assets::open(at).unwrap(), &format!("{car}.kfm")));
        assert_eq!(stock(&install), [true; 3]);
        let paint = Model::load(&game, "Mail_Car_v2.nif").unwrap().parts;
        let paint = paint.iter().filter_map(|p| p.texture.clone()).find(|t| !t.to_ascii_lowercase().contains("wheel")).unwrap();
        for own in ["Mail_Car_v2.kfm", "Mail_Car_v2.nif", paint.as_str()] {
            // the player's mod
            let pack = install.join("Packs/Own cars");
            put(&pack.join("Assets"), own);
            assert_eq!(stock(&install), [false, true, true], "{own} of a mod");
            std::fs::remove_dir_all(&pack).unwrap();
            // the player's map
            let map = top.join("map");
            put(&map, own);
            std::fs::write(map.join("RRT_Scenario_own.xml"), "").unwrap();
            let scenario = crate::files::Map::open(&install, &map, &map.join("RRT_Scenario_own.xml"));
            assert_eq!(stock(&scenario), [false, true, true], "{own} of a map");
            std::fs::remove_dir_all(&map).unwrap();
        }
        // other wheels are welcome
        put(&install.join("Packs/Wheels/Assets"), "WheelsAndHitch_Late_Diff_256.dds");
        assert_eq!(stock(&install), [true; 3]);
        std::fs::remove_dir_all(top).unwrap();
    }
}
