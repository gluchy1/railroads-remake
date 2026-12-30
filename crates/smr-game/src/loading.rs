//! The screen shown while a game is made or read: a picture over the whole window
//! with its title and story and, on the plate below, what is being done.

use crate::pace::next_frame;
use crate::ui::{self, Face, UiTex};
use macroquad::prelude::*;
use std::path::Path;

/// What a new game says it does, in this order. A saved
/// one says the first two and the last.
const STEPS: [&str; 9] = [
    "Contemplating Skyscrapers",
    "Loading Cattle Cars",
    "Dividing Money",
    "Shovelling Coal",
    "Miscounting Rivets",
    "Tinkering with Supply and Demand",
    "Standardizing Rail Gauge",
    "Posting Schedules",
    "Building Up Steam",
];

/// One of RRT_Loadscreens.xml: a patent or a baron.
pub struct Loading {
    saved: bool,
    picture: String,
    patent: bool,
    title: String,
    story: String,
}

impl Loading {
    pub fn new(install: &Path, drawn: usize, saved: bool) -> Self {
        // read as text: the XML reader drops what follows a <BR/> inside szDescription
        let raw = std::fs::read(smr_game::files::file(install, "Assets/XML/RRT_Loadscreens.xml")).unwrap_or_default();
        let raw = String::from_utf8_lossy(&raw);
        let all: Vec<&str> = raw.split("<Loadscreen>").skip(1).collect();
        let one = all.get(drawn % all.len().max(1)).copied().unwrap_or_default();
        let field = |tag: &str| {
            let (_, rest) = one.split_once(&format!("<{tag}>"))?;
            Some(rest.split_once(&format!("</{tag}>"))?.0.trim().replace("&amp;", "&"))
        };
        let field = |tag| field(tag).unwrap_or_default();
        Self {
            saved,
            picture: field("szFilename"),
            patent: field("szType").contains("PATENT"),
            title: field("szTitle"),
            story: field("szDescription"),
        }
    }

    pub fn draw(&self, tex: &mut UiTex, doing: &str) {
        crate::monkey::loading();
        crate::pointer::want(crate::pointer::Kind::Watch);
        // places grow with the window, letters do not
        let k = crate::fame::backdrop(tex, &self.picture);
        let (x, wide) = ((520.0 * k.x).floor(), (440.0 * k.x).floor());
        let (ink, shade) = if self.patent { ([58, 12, 16], 128) } else { ([255; 3], 64) };
        let (ink, shade) = (Color::from_rgba(ink[0], ink[1], ink[2], 255), Color::from_rgba(shade, shade, shade, 255));
        // the title stands on the bottom of its place
        let title = ui::broken(&self.title, |l| ui::typed_width(l, 48.0, Face::Normal) <= wide);
        let bottom = (242.0 * k.y).floor() + (120.0 * k.y).floor();
        for (i, line) in title.iter().rev().enumerate() {
            ui::dropped(line, x, bottom - 11.0 - 54.0 * i as f32, 48.0, Face::Normal, ink, shade);
        }
        let story = ui::broken(&self.story, |l| ui::typed_width(l, 14.0, Face::Normal) <= wide);
        for (i, line) in story.iter().enumerate() {
            let y = (370.0 * k.y).floor() + 18.0 * i as f32 + 13.0;
            ui::soft(line, x, y, Face::Normal, ink, shade);
        }
        let (left, room) = ((327.0 * k.x).floor(), (373.0 * k.x).floor());
        let middle = (680.0 * k.y).floor() + ((34.0 * k.y).floor() * 0.5).floor();
        ui::bright(doing, ui::middle(doing, 14.0, Face::Bold, left, room), middle + 4.0);
    }

    /// Says what is done from now on; the work itself holds the window up. Keys pressed meanwhile
    /// are lost.
    pub async fn step(&self, tex: &mut UiTex, step: usize) {
        crate::perf::loading(step);
        self.draw(tex, STEPS[if self.saved && step > 1 { 8 } else { step }]);
        next_frame().await;
    }

    /// The last step goes on: so many of all things that take their time are there.
    pub async fn progress(&self, tex: &mut UiTex, done: usize, all: usize) {
        let doing = smr_game::lang::tr(STEPS[8]);
        self.draw(tex, &format!("{doing} ({done}/{all})"));
        next_frame().await;
    }
}
