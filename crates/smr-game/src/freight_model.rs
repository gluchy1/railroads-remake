//! The kinds of our American goods cars, each in a file of its own, and the letters on all our cars.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Refrigerator cars for food, of wood and of steel.
    WoodenBox,
    SteelBox,
    CoalHopper,
    /// The same with a load of ore.
    OreHopper,
    Tank,
}

impl Kind {
    /// The highest point of the car over the rails, without the brake wheel and railings: the running
    /// board, the rim of the hopper, the lid of the dome.
    pub const fn height(self) -> f32 {
        match self {
            Self::WoodenBox => 50.0,
            Self::SteelBox => 53.0,
            Self::CoalHopper | Self::OreHopper => 41.5,
            Self::Tank => 49.5,
        }
    }
}

/// The strokes of a letter, 4 wide and 6 high. Lines of two marks go straight, in the others the
/// corners are rounded.
pub(crate) fn letter(ch: char) -> Vec<Vec<[f32; 2]>> {
    let (round, straight): (&[&str], &[&str]) = match ch {
        '0' | 'O' => (&["010516364541301001"], &[]),
        '1' => (&[], &["142620", "1030"]),
        '2' => (&["04051636454400"], &["0040"]),
        '3' => (&["05163645443313", "13334241301001"], &[]),
        '4' => (&[], &["30360242"]),
        '5' => (&["0314344341301001"], &["460603"]),
        '6' => (&["453616050110304143341403"], &[]),
        '7' => (&[], &["064610"]),
        '8' => (&["130405163645443313", "130201103041423313"], &[]),
        '9' => (&["011030414536160503123243"], &[]),
        'A' => (&[], &["002640", "1232"]),
        'B' => (&["063645443303", "033342413000"], &["0006"]),
        'C' => (&["4536160501103041"], &[]),
        'D' => (&["062645412000"], &["0006"]),
        'E' => (&[], &["46060040", "0333"]),
        'F' => (&[], &["460600", "0333"]),
        'G' => (&["4536160501103041"], &["414323"]),
        'H' => (&[], &["0006", "4046", "0343"]),
        'I' => (&[], &["2026"]),
        'K' => (&[], &["0006", "4602", "1340"]),
        'L' => (&[], &["060040"]),
        'M' => (&[], &["0006224640"]),
        'N' => (&[], &["00064046"]),
        'P' => (&["063645443303"], &["0006"]),
        'R' => (&["063645443303"], &["0006", "2340"]),
        'S' => (&["453616050413334241301001"], &[]),
        'T' => (&[], &["0646", "2620"]),
        'U' => (&["060110304146"], &[]),
        'V' => (&[], &["062046"]),
        'W' => (&[], &["0610243046"]),
        'X' => (&[], &["0046", "0640"]),
        'Y' => (&[], &["062346", "2320"]),
        '-' => (&[], &["1333"]),
        _ => (&[], &[]),
    };
    let points = |s: &&str| s.as_bytes().as_chunks::<2>().0.iter().map(|p| p.map(|c| f32::from(c - b'0'))).collect::<Vec<_>>();
    // cut the corners off, three times
    let soft = |s: &&str| {
        (0..3).fold(points(s), |p, _| {
            let mut q = vec![p[0]];
            for w in p.windows(2) {
                q.extend([0.25, 0.75].map(|t| [0, 1].map(|k| w[0][k] + (w[1][k] - w[0][k]) * t)));
            }
            q.push(p[p.len() - 1]);
            q
        })
    };
    round.iter().map(soft).chain(straight.iter().map(points)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_stay_in_their_box_and_round_ones_are_soft() {
        for ch in "0123456789ABCDEFGHIKLMNOPRSTUVWXY-".chars() {
            let lines = letter(ch);
            assert!(!lines.is_empty(), "{ch}");
            assert!(lines.iter().flatten().all(|p| (0.0..=4.0).contains(&p[0]) && (0.0..=6.0).contains(&p[1])), "{ch}");
        }
        assert!(letter('0')[0].len() > 40 && letter('L')[0].len() == 3 && letter(' ').is_empty());
    }
}
