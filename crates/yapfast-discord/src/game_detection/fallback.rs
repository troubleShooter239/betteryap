//! Names Wine and Heroic games that no other rule knows.

use std::{
    env, fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

use serde_json::Value;

/// Heroic's games: where each is, lowercase, and its title. A folder ends in
/// `/` and has all in it; anything else is one executable.
pub(super) type Library = Vec<(String, String)>;

const SKIP: &[&str] = &[
    "/windows/",
    "/common files/",
    "/rockstar games/launcher/",
    "/social club/",
    "/epic games/launcher/",
    "redist",
    "/steamapps/common/",
    "/compatibilitytools.d/",
    "/heroic/tools/",
    "installer",
    "setup",
    "unins",
];

fn clean(path: &str) -> String {
    let path = path.trim_matches('"').replace('\\', "/");
    path.strip_prefix("Z:")
        .or_else(|| path.strip_prefix("z:"))
        .unwrap_or(&path)
        .to_owned()
}

fn json(path: &Path) -> Value {
    fs::read(path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default()
}

fn folder(path: &str) -> Option<&str> {
    path.trim_end_matches('/').rsplit('/').next()
}

fn entry(library: &mut Library, directory: Option<&str>, title: Option<&str>) {
    if let (Some(directory), Some(title)) = (directory, title) {
        let directory = clean(directory).trim_end_matches('/').to_lowercase();
        if directory.len() > 1 {
            library.push((format!("{directory}/"), title.to_owned()));
        }
    }
}

fn read(root: &Path, library: &mut Library) {
    let epic = json(&root.join("legendaryConfig/legendary/installed.json"));
    for game in epic.as_object().into_iter().flatten().map(|(_, game)| game) {
        entry(
            library,
            game["install_path"].as_str(),
            game["title"].as_str(),
        );
    }
    let gog = json(&root.join("gog_store/installed.json"));
    for game in gog["installed"].as_array().into_iter().flatten() {
        let directory = game["install_path"].as_str();
        entry(library, directory, directory.and_then(folder));
    }
    let added = json(&root.join("sideload_apps/library.json"));
    for game in added["games"].as_array().into_iter().flatten() {
        // Only the program itself: one added by hand can sit in a folder it
        // shares, such as Downloads or /usr/bin.
        let executable = game["install"]["executable"].as_str().map(clean);
        if let (Some(executable), Some(title)) = (executable, game["title"].as_str())
            && executable.len() > 1
        {
            library.push((executable.to_lowercase(), title.to_owned()));
        }
    }
}

pub(super) fn library() -> Library {
    let mut library = Library::new();
    if let Some(home) = env::var_os("HOME") {
        for root in [
            ".config/heroic",
            ".var/app/com.heroicgameslauncher.hgl/config/heroic",
        ] {
            read(&Path::new(&home).join(root), &mut library);
        }
    }
    library
}

const FOLDERS: &[&str] = &[
    "games",
    "downloads",
    "documents",
    "desktop",
    "home",
    "programfiles",
    "programfilesx86",
    "users",
    "default",
    "prefixes",
    "heroic",
    "steam",
    "local",
];

pub(super) fn key(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Where a Wine game's exe is, whichever drive it was started from.
fn exe_file(pid: u32, path: &str) -> Option<PathBuf> {
    if Path::new(path).is_file() {
        return Some(path.into());
    }
    let file = path.rsplit('/').next()?.to_lowercase();
    fs::read_to_string(format!("/proc/{pid}/maps"))
        .ok()?
        .lines()
        .filter_map(|line| line.find('/').map(|at| &line[at..]))
        .find(|mapped| {
            mapped
                .rsplit('/')
                .next()
                .is_some_and(|name| name.to_lowercase() == file)
        })
        .map(PathBuf::from)
}

fn resources(path: &Path) -> Option<Vec<u8>> {
    let mut file = fs::File::open(path).ok()?;
    let mut head = Vec::new();
    (&mut file).take(4096).read_to_end(&mut head).ok()?;
    let short = |at: usize| Some(u16::from_le_bytes(head.get(at..at + 2)?.try_into().ok()?));
    let long = |at: usize| Some(u32::from_le_bytes(head.get(at..at + 4)?.try_into().ok()?));
    let pe = long(0x3c)? as usize;
    if !head.starts_with(b"MZ") || head.get(pe..pe.checked_add(4)?)? != b"PE\0\0" {
        return None;
    }
    let table = pe + 24 + short(pe + 20)? as usize;
    let section = (0..short(pe + 6)? as usize)
        .map(|index| table + index * 40)
        .find(|&at| head.get(at..at + 8) == Some(b".rsrc\0\0\0".as_slice()))?;
    file.seek(SeekFrom::Start(long(section + 20)?.into()))
        .ok()?;
    let mut data = Vec::new();
    file.take(u64::from(long(section + 16)?).min(64 << 20))
        .read_to_end(&mut data)
        .ok()?;
    Some(data)
}

fn value(data: &[u8], name: &str) -> Option<String> {
    let needle: Vec<u8> = format!("{name}\0")
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let at = data.windows(needle.len()).position(|part| part == needle)?;
    let units: Vec<u16> = data[at + needle.len()..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .skip_while(|&unit| unit == 0)
        .take_while(|&unit| unit != 0)
        .take(128)
        .collect();
    String::from_utf16(&units).ok()
}

/// The titles stored in an exe.
fn titles(path: &Path) -> Vec<String> {
    let Some(data) = resources(path) else {
        return Vec::new();
    };
    ["ProductName", "FileDescription"]
        .iter()
        .filter_map(|name| value(&data, name))
        .collect()
}

/// The title of the library's game this lowercase path is, or is in.
fn library_title<'a>(library: &'a Library, path: &str) -> Option<&'a str> {
    library
        .iter()
        .filter(|(place, _)| path == place || (place.ends_with('/') && path.starts_with(place)))
        .max_by_key(|(place, _)| place.len())
        .map(|(_, title)| title.as_str())
}

/// The names of the folders a program is in, the nearest first. Those above
/// a Wine drive name its prefix, which launchers and tools run in as well,
/// and the user's own folder isn't a game's.
fn folder_names(path: &str, user: &str) -> Vec<String> {
    path.rsplit('/')
        .skip(1)
        .take_while(|folder| !folder.eq_ignore_ascii_case("drive_c"))
        .map(key)
        .filter(|name| *name != user && !FOLDERS.contains(&name.as_str()))
        .take(4)
        .filter(|name| name.len() >= 4)
        .collect()
}

/// Names the game could be listed under, the likeliest first.
pub(super) fn candidates(
    pid: u32,
    path: &str,
    cwd: Option<&Path>,
    wine: bool,
    library: &Library,
) -> Vec<String> {
    let mut path = clean(path);
    let drive = path.as_bytes().get(1) == Some(&b':');
    if !path.starts_with('/') && !drive {
        let Some(cwd) = cwd else {
            return Vec::new();
        };
        path = format!("{}/{path}", cwd.to_string_lossy());
    }
    let lower = path.to_lowercase();
    if SKIP.iter().any(|part| lower.contains(part)) {
        return Vec::new();
    }
    let title = library_title(library, &lower).map(key);
    let stored = wine
        .then(|| exe_file(pid, &path))
        .flatten()
        .map(|file| titles(&file))
        .unwrap_or_default();
    let folders = if wine {
        let home = env::var_os("HOME").unwrap_or_default();
        let user = Path::new(&home).file_name().unwrap_or_default();
        folder_names(&path, &key(&user.to_string_lossy()))
    } else {
        Vec::new()
    };
    title
        .into_iter()
        .chain(stored.iter().map(|name| key(name)))
        .chain(folders)
        .filter(|name| name.len() >= 4)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_title_in_an_exe() {
        let mut exe = vec![0u8; 0x200];
        exe[..2].copy_from_slice(b"MZ");
        exe[0x3c] = 0x40;
        exe[0x40..0x44].copy_from_slice(b"PE\0\0");
        exe[0x46] = 1;
        exe[0x58..0x60].copy_from_slice(b".rsrc\0\0\0");
        let data: Vec<u8> = "ProductName\0\0Red Dead Redemption 2\0"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        exe[0x68] = data.len() as u8;
        exe[0x6d] = 2;
        exe.extend(data);
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), exe).unwrap();
        assert_eq!(titles(file.path()), ["Red Dead Redemption 2"]);
    }

    #[test]
    fn a_program_added_to_heroic_names_only_itself() {
        let heroic = tempfile::tempdir().unwrap();
        std::fs::create_dir(heroic.path().join("sideload_apps")).unwrap();
        std::fs::write(
            heroic.path().join("sideload_apps/library.json"),
            r#"{"games":[{"title":"Hades","install":{"executable":"/usr/bin/Hades"}}]}"#,
        )
        .unwrap();
        std::fs::create_dir(heroic.path().join("gog_store")).unwrap();
        std::fs::write(
            heroic.path().join("gog_store/installed.json"),
            r#"{"installed":[{"install_path":"/games/Stray"}]}"#,
        )
        .unwrap();
        let mut library = Library::new();
        read(heroic.path(), &mut library);
        assert_eq!(library_title(&library, "/usr/bin/hades"), Some("Hades"));
        assert_eq!(library_title(&library, "/usr/bin/bash"), None);
        assert_eq!(library_title(&library, "/games/stray/bin/x"), Some("Stray"));
        assert_eq!(library_title(&library, "/games/stray2/x"), None);
    }

    #[test]
    fn folders_name_a_game_but_not_its_prefix_or_the_user() {
        assert_eq!(
            folder_names("/home/rust/Games/Red Dead Redemption 2/RDR2.exe", "rust"),
            ["reddeadredemption2"]
        );
        assert_eq!(
            folder_names(
                "/home/rust/Games/overwatch/drive_c/Program Files (x86)/Battle.net/Battle.net.exe",
                "rust"
            ),
            ["battlenet"]
        );
    }

    #[test]
    fn names_are_looked_up_for_several_programs_at_once() {
        let list = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(
            list.path(),
            r#"[{"name":"Stray","executables":[{"os":"win32","name":"a.exe"}]},
                {"name":"Red Dead Redemption 2","executables":[{"os":"win32","name":"b.exe"}]}]"#,
        )
        .unwrap();
        let catalog = super::super::Catalog::read(list.path()).unwrap();
        let programs = [
            vec!["reddeadredemption2".to_owned(), "stray".to_owned()],
            vec!["notlisted".to_owned()],
            vec!["notlisted".to_owned(), "stray".to_owned()],
        ];
        let names: Vec<_> = catalog
            .named(&programs)
            .into_iter()
            .map(|game| game.map(|game| game.name.to_string()))
            .collect();
        assert_eq!(
            names,
            [
                Some("Red Dead Redemption 2".to_owned()),
                None,
                Some("Stray".to_owned())
            ]
        );
    }
}
