//! A higher body from the same drawing. Windows, doors' glass, rails, rivets and everything below
//! keep their size: there is more plain wall below the windows and in a narrow strip above them, and
//! the roof gets a higher curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Raise {
    /// Where the wall below the windows grows, and by how much.
    pub repeat: [f32; 2],
    /// A part of the wall above the windows, and by how much it grows.
    pub band: ([f32; 2], f32),
    /// The same for the curve of the roof. What stands above it is only lifted.
    pub roof: ([f32; 2], f32),
}

impl Raise {
    pub fn by(&self) -> f32 {
        self.repeat[1] + self.band.1 + self.roof.1
    }

    /// Where a point of the drawing goes that does not lie in the wall that is added.
    pub fn up(&self, z: f32) -> f32 {
        let [top, more] = self.repeat;
        let mut to = if z > top { z + more } else { z };
        for ([low, high], more) in [self.band, self.roof] {
            to += more * ((z - low) / (high - low)).clamp(0.0, 1.0);
        }
        to
    }
}
