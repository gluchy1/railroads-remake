//! Where the game's files are: the install, which nothing is written to, with folders laid over it:
//! the official patch 1.1 and the player's mods. Such a folder has the tree of the install
//! (`Assets`, `Resource`); `CustomAssets` in it stands for `Assets`, as in the original.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The patch in a folder of its own beside the game's `Assets`.
pub const PATCH: &str = "Patch";

/// Not taken from the patch: it only strikes the fort, which no scenario has, off the table of
/// industries. That moves the others in it, and games begun before would find another map.
const NOT_FROM_PATCH: &str = "Assets/XML/RRT_Industries.xml";

/// `rel` under `root`, if it is there. The letter case does not matter, whatever the disk thinks of
/// it: the game asks for `Grass_Patch01.dds` and ships `Grass_patch01.dds`.
pub fn cased(root: &Path, rel: &str) -> Option<PathBuf> {
    let exact = root.join(rel);
    if exact.exists() {
        return Some(exact);
    }
    // there the disk has already looked
    if cfg!(windows) {
        return None;
    }
    listed(root, &rel.split(['/', '\\']).filter(|p| !p.is_empty()).collect::<Vec<_>>())
}

/// The same from the lists of the folders. Of names that differ in case only (`Assets` beside
/// `assets`) each is looked into, the one that is written the same first.
fn listed(at: &Path, parts: &[&str]) -> Option<PathBuf> {
    let Some((part, rest)) = parts.split_first() else { return Some(at.to_path_buf()) };
    let is = |p: &PathBuf| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case(part));
    let mut same: Vec<PathBuf> = std::fs::read_dir(at).ok()?.flatten().map(|e| e.path()).filter(is).collect();
    same.sort_by_key(|p| (!p.ends_with(part), p.clone()));
    same.iter().find_map(|p| listed(p, rest))
}

/// The patch: `SMR_PATCH_DIR` (empty = do without), then the one beside the `Assets`.
pub fn patch(install: &Path) -> Option<PathBuf> {
    let found = |p: &PathBuf| p.is_absolute() && cased(p, "Assets").is_some_and(|a| a.is_dir());
    match std::env::var_os("SMR_PATCH_DIR") {
        Some(dir) => Some(PathBuf::from(dir)).filter(found),
        None => cased(install, PATCH).filter(found),
    }
}

/// The install's own version of a file of the patch.
pub fn unpatched(install: &Path, path: PathBuf) -> PathBuf {
    let own = patch(install).and_then(|p| cased(install, path.strip_prefix(p).ok()?.to_str()?));
    own.unwrap_or(path)
}

/// Whether the install has the patch in it, as the copies sold today have: its table of industries is
/// without the fort.
#[cfg(test)]
pub fn patched_itself(install: &Path) -> bool {
    std::fs::read(install.join(NOT_FROM_PATCH)).is_ok_and(|b| !String::from_utf8_lossy(&b).contains("<szName>Fort<"))
}

/// Folders with mods: `SMR_MODS_DIR`, `mods` next to the program (or beside the bundle of macOS)
/// and `mods` where the saves are.
pub fn mod_folders() -> Vec<PathBuf> {
    let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    let beside = beside.into_iter().flat_map(|d| [d.join("mods"), d.join("../../../mods")]);
    std::env::var_os("SMR_MODS_DIR")
        .map(PathBuf::from)
        .into_iter()
        .chain(beside)
        .chain([crate::health::documents().join("mods")])
        .filter(|d| d.is_dir())
        .collect()
}

/// The folders under `top` (itself, or at most three below) that hold one of `parts`, by name.
fn holding(top: &Path, parts: &[&str], depth: u32, out: &mut Vec<PathBuf>) {
    let mut inside: Vec<PathBuf> =
        std::fs::read_dir(top).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    inside.sort();
    let is = |p: &PathBuf| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| parts.iter().any(|x| n.eq_ignore_ascii_case(x)));
    if inside.iter().any(is) {
        out.push(top.to_path_buf());
    } else if depth > 0 {
        inside.iter().for_each(|p| holding(p, parts, depth - 1, out));
    }
}

/// What is laid over the install, the strongest first: mods by name, then the patch.
fn laid(install: &Path) -> &'static [PathBuf] {
    static LAID: OnceLock<Vec<PathBuf>> = OnceLock::new();
    LAID.get_or_init(|| {
        let mut all = Vec::new();
        mod_folders().iter().for_each(|d| holding(d, &["Assets", "CustomAssets", "Resource"], 3, &mut all));
        all.extend(patch(install));
        all
    })
}

#[cfg(not(test))]
fn bare() -> bool {
    false
}

#[cfg(test)]
thread_local! {
    static BARE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn bare() -> bool {
    BARE.get()
}

/// While it lives this thread reads the install alone: what was measured on version 1.0.
#[cfg(test)]
pub struct First;

#[cfg(test)]
impl First {
    pub fn version() -> Self {
        BARE.set(true);
        Self
    }
}

#[cfg(test)]
impl Drop for First {
    fn drop(&mut self) {
        BARE.set(false);
    }
}

/// Where `path` is, the strongest first; the install last.
fn places<'a>(install: &'a Path, path: &'a str) -> impl Iterator<Item = PathBuf> + 'a {
    let laid = if bare() { &[] } else { laid(install) };
    let mods = laid.len() - usize::from(path == NOT_FROM_PATCH && !laid.is_empty() && patch(install).is_some());
    let of = move |root: &PathBuf| {
        let custom = path.strip_prefix("Assets").and_then(|rest| cased(root, &format!("CustomAssets{rest}")));
        custom.into_iter().chain(cased(root, path))
    };
    laid[..mods].iter().flat_map(of).chain(std::iter::once_with(move || cased(install, path)).flatten())
}

/// The file the game means by a path from the root of the install.
pub fn file(install: &Path, path: &str) -> PathBuf {
    places(install, path).next().unwrap_or_else(|| install.join(path))
}

/// A folder of the game with all that is laid over it, the strongest first.
#[derive(Clone, Debug)]
pub struct Folder(Vec<PathBuf>);

impl Folder {
    pub fn new(install: &Path, path: &str) -> Self {
        Self(places(install, path).filter(|p| p.is_dir()).collect())
    }

    pub fn all(&self) -> &[PathBuf] {
        &self.0
    }

    pub fn exists(&self) -> bool {
        !self.0.is_empty()
    }

    /// The file of that name.
    pub fn join(&self, name: impl AsRef<Path>) -> PathBuf {
        let name = name.as_ref();
        let there = |d: &PathBuf| name.to_str().and_then(|n| cased(d, n));
        self.0.iter().find_map(there).or_else(|| self.0.last().map(|d| d.join(name))).unwrap_or_default()
    }

    /// Everything in it, a name that is there more than once from the strongest only.
    pub fn list(&self) -> Vec<PathBuf> {
        let mut seen = std::collections::HashSet::new();
        let inside = |d: &PathBuf| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
        self.0.iter().flat_map(inside).filter(|p| seen.insert(p.file_name().map(|n| n.to_ascii_lowercase()))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_letter_case_of_names_does_not_matter() {
        let _alone = First::version();
        let top = std::env::temp_dir().join(format!("smr-case-{}", std::process::id()));
        std::fs::create_dir_all(top.join("Assets/Terrain")).unwrap();
        std::fs::write(top.join("Assets/Terrain/Grass_patch01.dds"), "").unwrap();
        let there = Some(top.join("Assets/Terrain/Grass_patch01.dds"));
        assert_eq!(listed(&top, &["assets", "TERRAIN", "Grass_Patch01.dds"]), there);
        assert_eq!(listed(&top, &["Assets", "Terrain", "Grass_patch02.dds"]), None);
        for asked in ["Assets/Terrain/Grass_patch01.dds", "Assets/Terrain/Grass_Patch01.dds", "assets/terrain/grass_patch01.DDS"] {
            assert!(cased(&top, asked).is_some_and(|p| p.is_file()), "{asked}");
            assert!(file(&top, asked).is_file(), "{asked}");
        }
        assert!(Folder::new(&top, "Assets/terrain").join("GRASS_patch01.dds").is_file());
        assert_eq!(cased(&top, "Assets/Grass_patch01.dds"), None);
        std::fs::remove_dir_all(&top).unwrap();
    }

    // Only where the disk tells the case apart can both be there.
    #[test]
    #[cfg(target_os = "linux")]
    fn of_two_folders_with_one_name_both_are_looked_into() {
        let top = std::env::temp_dir().join(format!("smr-twins-{}", std::process::id()));
        for f in ["Assets/XML/a.xml", "assets/xml/b.xml", "assets/xml/A.xml"] {
            std::fs::create_dir_all(top.join(f).parent().unwrap()).unwrap();
            std::fs::write(top.join(f), "").unwrap();
        }
        assert_eq!(cased(&top, "Assets/XML/B.xml"), Some(top.join("assets/xml/b.xml")));
        assert_eq!(cased(&top, "Assets/XML/A.XML"), Some(top.join("Assets/XML/a.xml")));
        std::fs::remove_dir_all(&top).unwrap();
    }

    #[test]
    fn mods_are_found_below_their_folder() {
        let top = std::env::temp_dir().join(format!("smr-mods-{}", std::process::id()));
        for d in ["b/deep/er/CustomAssets/XML", "a/Assets", "c/readme", "d/1/2/3/4/Assets"] {
            std::fs::create_dir_all(top.join(d)).unwrap();
        }
        let mut found = Vec::new();
        holding(&top, &["Assets", "CustomAssets"], 3, &mut found);
        assert_eq!(found, [top.join("a"), top.join("b/deep/er")]);
        std::fs::remove_dir_all(&top).unwrap();
    }

    #[test]
    #[ignore = "needs the original game"]
    fn the_patch_stands_before_the_install() {
        let install = crate::world::install_dir();
        let Some(patch) = patch(&install) else { return };
        assert_eq!(file(&install, "Assets/XML/RRT_Difficulty.xml"), patch.join("Assets/XML/RRT_Difficulty.xml"));
        assert_eq!(file(&install, "Assets/XML/RRT_Goods.xml"), install.join("Assets/XML/RRT_Goods.xml"));
        let xml = Folder::new(&install, "Assets/XML");
        assert_eq!(xml.join("RRT_Patents.xml"), patch.join("Assets/XML/RRT_Patents.xml"));
        assert_eq!(xml.join("RRT_Eras.xml"), install.join("Assets/XML/RRT_Eras.xml"));
        assert_eq!(file(&install, NOT_FROM_PATCH), install.join(NOT_FROM_PATCH));
        assert_eq!(xml.list().iter().filter(|p| p.ends_with("RRT_Cities.xml")).count(), 1);
    }
}
