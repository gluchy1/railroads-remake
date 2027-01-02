//! What the towns look like in a year and a part of the world: how their streets are laid and how many of their
//! chimneys smoke. Sources in docs/towns.md.

use smr_game::paving::Laid;

/// How many of the chimneys smoke, as a part of the most there ever were: wood and coal from the
/// start, most from about 1870 to 1930, then central heating, gas and oil.
pub fn smoke(year: i32) -> f32 {
    const YEARS: [(i32, f32); 5] = [(1830, 0.75), (1870, 1.0), (1930, 1.0), (1960, 0.45), (1990, 0.25)];
    between(&YEARS, year)
}

/// The part of the places for lanterns in the streets that have one: few oil and gas lamps at first, gas in
/// every town by and by, electric light from the eighties on.
pub fn lanterns(year: i32) -> f32 {
    const YEARS: [(i32, f32); 6] = [(1828, 0.1), (1850, 0.22), (1880, 0.36), (1910, 0.5), (1935, 0.6), (1970, 0.7)];
    between(&YEARS, year)
}

/// What lies between the years of a list.
fn between(years: &[(i32, f32)], year: i32) -> f32 {
    let k = years.iter().position(|y| y.0 > year).unwrap_or(years.len());
    match (k.checked_sub(1).map(|k| years[k]), years.get(k)) {
        (Some(a), Some(b)) => a.1 + (b.1 - a.1) * (year - a.0) as f32 / (b.0 - a.0) as f32,
        _ => years[k.min(years.len() - 1)].1,
    }
}

/// The part of the world a map shows, as far as its streets differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Britain,
    France,
    Germany,
    Balkans,
    Northeast,
    Midwest,
    Northwest,
    Southwest,
    /// Invented land and maps of mods, by the engines sold there.
    Europe,
    America,
}

impl Region {
    /// By what the game calls most of the towns, so other maps with them are right too.
    pub fn of(world: &smr_game::world::World) -> Self {
        Self::by(world.cities.iter().map(|c| c.tag.as_str()), world.europe)
    }

    fn by<'a>(towns: impl Iterator<Item = &'a str> + Clone, europe: bool) -> Self {
        const TOWNS: [(&str, Region); 9] = [
            ("TAG_UK_", Region::Britain),
            ("TAG_FRANCE_", Region::France),
            ("TAG_GERMANY_", Region::Germany),
            ("TAG_MP_03_", Region::Balkans),
            ("TAG_US_NORTHEAST_", Region::Northeast),
            ("TAG_US_MIDWEST_", Region::Midwest),
            ("TAG_US_NORTHWEST_", Region::Northwest),
            ("TAG_US_SOUTHWEST_", Region::Southwest),
            ("TAG_US_EAST_", Region::Northeast),
        ];
        let all = towns.clone().count();
        let most = TOWNS.iter().find(|t| 2 * towns.clone().filter(|n| n.starts_with(t.0)).count() > all);
        most.map_or(if europe { Self::Europe } else { Self::America }, |t| t.1)
    }
}

/// Stone and pavements begin in the middle of the large towns. Europe has them early, and keeps the
/// stones of its old towns; America lays granite blocks, from the seventies on much brick, and then
/// more asphalt. That starts with a few streets of the capitals, about 1870 to 1877. Each region takes
/// the stone it has near by.
pub fn paving(year: i32, region: Region) -> Laid {
    use Region::*;
    let from = |first: i32, last: i32| ((year - first) as f32 / (last - first) as f32).clamp(0.0, 1.0);
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
    const GRANITE: [f32; 3] = [0.145, 0.128, 0.100];
    const BRICK: [f32; 3] = [0.20, 0.092, 0.060];
    const PLANKS: [f32; 3] = [0.165, 0.122, 0.076];
    const CONCRETE: [f32; 3] = [0.272, 0.246, 0.196];
    let europe = Laid {
        stones: 0.45 + 0.5 * from(1828, 1900),
        walks: 0.15 + 0.75 * from(1828, 1910),
        asphalt: 0.55 * from(1876, 1955),
        color: [0.150, 0.130, 0.098],
        flags: [0.285, 0.24, 0.17],
        broken: [0.205, 0.178, 0.132],
        earth: [0.17, 0.12, 0.072],
    };
    let america = Laid {
        stones: 0.1 + 0.75 * from(1835, 1905),
        walks: 0.05 + 0.85 * from(1835, 1910),
        asphalt: 0.95 * from(1875, 1950),
        color: mix(GRANITE, BRICK, 0.6 * from(1875, 1900)),
        ..europe
    };
    match region {
        Europe => europe,
        America => america,
        // granite from Scotland in the roads, buff York stone beside them
        Britain => Laid {
            stones: 0.5 + 0.45 * from(1828, 1880),
            walks: 0.25 + 0.68 * from(1828, 1900),
            asphalt: 0.6 * from(1869, 1955),
            color: [0.136, 0.130, 0.116],
            flags: [0.292, 0.244, 0.160],
            ..europe
        },
        // yellowish sandstone from Fontainebleau
        France => Laid { color: [0.176, 0.149, 0.101], flags: [0.262, 0.236, 0.186], ..europe },
        // granite slabs from Silesia and Lusatia in the pavements
        Germany => Laid { flags: [0.272, 0.240, 0.184], ..europe },
        // stones out of the rivers from 1824, set ones from 1864 and only in the main streets
        Balkans => Laid {
            stones: 0.1 + 0.15 * from(1824, 1860) + 0.45 * from(1864, 1930),
            walks: 0.05 + 0.6 * from(1864, 1930),
            asphalt: 0.45 * from(1895, 1955),
            color: [0.158, 0.138, 0.108],
            flags: [0.268, 0.234, 0.176],
            earth: [0.182, 0.132, 0.082],
            ..europe
        },
        // granite blocks, bluestone beside them, less brick
        Northeast => Laid {
            stones: 0.2 + 0.68 * from(1835, 1900),
            walks: 0.12 + 0.8 * from(1835, 1905),
            color: mix([0.140, 0.130, 0.112], BRICK, 0.25 * from(1880, 1900)),
            flags: mix([0.205, 0.206, 0.190], CONCRETE, 0.6 * from(1900, 1940)),
            ..america
        },
        // blocks of wood from 1857 until brick came, planks to walk on
        Midwest => Laid {
            color: mix(PLANKS, BRICK, 0.85 * from(1880, 1900)),
            flags: mix([0.225, 0.175, 0.112], CONCRETE, from(1880, 1910)),
            ..america
        },
        // planks, from about 1890 on brick, basalt and sandstone
        Northwest => Laid {
            stones: 0.05 + 0.7 * from(1850, 1910),
            walks: 0.05 + 0.8 * from(1850, 1915),
            color: mix(PLANKS, [0.152, 0.104, 0.080], from(1885, 1905)),
            flags: mix([0.225, 0.175, 0.112], CONCRETE, from(1890, 1915)),
            earth: [0.150, 0.110, 0.070],
            ..america
        },
        // dust until 1887, then a little granite and soon asphalt
        Southwest => Laid {
            stones: -0.3 + 0.55 * from(1884, 1925),
            walks: 0.02 + 0.8 * from(1870, 1930),
            asphalt: 0.9 * from(1887, 1950),
            color: GRANITE,
            flags: mix([0.240, 0.190, 0.124], CONCRETE, from(1890, 1915)),
            broken: [0.226, 0.188, 0.132],
            earth: [0.212, 0.160, 0.100],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streets_are_laid_by_and_by() {
        use Region::*;
        for region in [Britain, France, Germany, Balkans, Northeast, Midwest, Northwest, Southwest, Europe, America] {
            let all = [1700, 1828, 1869, 1900, 1930, 1981].map(|y| paving(y, region));
            assert!(
                all.windows(2).all(|w| [|p: Laid| p.stones, |p: Laid| p.walks, |p: Laid| p.asphalt]
                    .iter()
                    .all(|of| of(w[0]) <= of(w[1]) && of(w[1]) <= 1.0)),
                "{region:?} {all:?}"
            );
            // nowhere before the first in the capitals, 1869
            assert_eq!(paving(1869, region).asphalt, 0.0, "{region:?}");
            // stone, earth and gravel: no colour out of place, and a pavement lighter than the road
            for l in all {
                assert!([l.color, l.flags, l.broken, l.earth].iter().flatten().all(|c| (0.05..0.31).contains(c)), "{region:?} {l:?}");
                assert!(l.flags[1] > l.color[1], "{region:?} {l:?}");
            }
        }
        assert!(paving(1869, Europe).stones > paving(1869, America).stones);
        assert!(paving(1869, Northeast).stones > paving(1869, Southwest).stones);
        // old towns keep their stones
        assert!(paving(1981, Germany).asphalt < 0.6);
    }

    #[test]
    fn a_region_is_known_by_its_towns() {
        let of = |names: &[&str], europe| Region::by(names.iter().copied(), europe);
        assert_eq!(of(&["Metropolis", "TAG_UK_NAME_LONDON", "TAG_UK_NAME_POOLE"], true), Region::Britain);
        assert_eq!(of(&["TAG_US_NORTHEAST_NAME_BALTIMORE"], false), Region::Northeast);
        assert_eq!((of(&["TAG_MP01_NAME_ALEXIA"], false), of(&[], true)), (Region::America, Region::Europe));
    }

    #[test]
    fn there_are_ever_more_lanterns() {
        let all = [1700, 1828, 1870, 1900, 1950, 2000].map(lanterns);
        assert!(all.is_sorted() && (all[0], all[5]) == (0.1, 0.7), "{all:?}");
    }

    #[test]
    fn chimneys_smoke_most_in_the_years_of_coal() {
        assert_eq!((smoke(1900), smoke(1700), smoke(2100)), (1.0, 0.75, 0.25));
        assert!(smoke(1850) > 0.75 && smoke(1960) < 0.5 && smoke(1945) > smoke(1960));
    }
}
