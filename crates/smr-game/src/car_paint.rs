//! The colours a player can give the cars of a train.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paint {
    pub rgb: [u8; 3],
}

pub const DARK_GREEN: Paint = Paint { rgb: [68, 86, 68] };
pub const MAROON: Paint = Paint { rgb: [96, 40, 44] };
pub const DARK_BLUE: Paint = Paint { rgb: [44, 62, 92] };
pub const BROWN: Paint = Paint { rgb: [92, 64, 46] };
pub const CREAM: Paint = Paint { rgb: [196, 186, 162] };
pub const GREY: Paint = Paint { rgb: [118, 122, 128] };
pub const BLACK: Paint = Paint { rgb: [40, 42, 45] };

/// The wooden coaches are sold in it. It is not among those to choose from.
pub const RED: Paint = Paint { rgb: [116, 30, 24] };

/// The bare steel of the streamliners, as the window shows it. It is not among those to choose from either.
pub const SILVER: Paint = Paint { rgb: [168, 174, 182] };

/// The band and the door frames of a mail car: light, but dark on a light body, so a part of its paint.
pub fn band(body: [u8; 3], light: [u8; 3]) -> [u8; 3] {
    if body.iter().map(|&c| u32::from(c)).sum::<u32>() > 480 { [92, 72, 52] } else { light }
}

/// Those to choose from, as they stand in the window.
pub const ALL: [Paint; 7] = [DARK_GREEN, MAROON, DARK_BLUE, BROWN, CREAM, GREY, BLACK];
