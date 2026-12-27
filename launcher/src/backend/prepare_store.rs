//! Choosing the Minecraft folder a preparation reads from: public Mojang downloads populate
//! Horizon's own hash-checked pinned store before falling back to borrowed launcher folders.

use super::{incomplete_or_not_found, MinecraftFrom};
use crate::sources;
use std::path::{Path, PathBuf};

/// The Minecraft folder a preparation whose game files are imported already reads: the sounds,
/// the title panorama, the fonts and the languages come from its asset store. It is the one
/// `resolve` found, linked into the official layout for another launcher's files; without one, the
/// chosen folder, and the preparation goes without them, saying so. Before, such a preparation
/// read the chosen folder as it was, which a Prism Launcher or Modrinth App install does not
/// keep its assets in: the game was silent and its title screen grey.
pub(super) fn assets_folder(
    resolved: Result<sources::Resolved, String>,
    chosen: &Path,
    version: &str,
    log: &dyn Fn(String),
) -> PathBuf {
    match resolved {
        Ok(sources::Resolved::Folder(dir)) => dir,
        Ok(sources::Resolved::NotFound(..)) => {
            log(format!(
                "Minecraft {version}'s assets were not found in any launcher folder: the game \
                 will be silent and the title screen plain"
            ));
            chosen.to_path_buf()
        }
        Err(e) => {
            log(format!("Minecraft {version}'s assets: {e}"));
            chosen.to_path_buf()
        }
    }
}

/// Result of trying to download or verify the pinned version in Horizon's own store.
pub(super) enum MojangDownload {
    /// Horizon's pinned store is ready.
    Ok,
    /// The download from Mojang failed.
    Failed(String),
    /// The download is unavailable; a borrowed launcher folder may still be used.
    Unavailable(String),
}

impl MojangDownload {
    pub(super) fn into_result(self) -> Result<(), String> {
        match self {
            Self::Ok => Ok(()),
            Self::Failed(e) | Self::Unavailable(e) => Err(e),
        }
    }
}

/// Callback that downloads and verifies Mojang's public game files in Horizon's pinned store.
pub(super) type MojangDownloader<'a> =
    &'a dyn Fn(&sources::Pins, &Path, sources::Fetch, &dyn Fn(String)) -> MojangDownload;

/// Inputs to [`prepare_minecraft_dir`].
pub(super) struct PrepareMinecraft<'a> {
    pub(super) chosen: &'a Path,
    pub(super) own: &'a Path,
    pub(super) known: &'a [(&'static str, PathBuf)],
    pub(super) linked: &'a Path,
    pub(super) pins: &'a sources::Pins,
    pub(super) whole: Option<&'a Path>,
    pub(super) reused: bool,
    pub(super) from: MinecraftFrom,
}

/// Picks the Minecraft folder a preparation reads from: for a successful public download, prefers
/// Horizon's own pinned store (`own`, keeping files already present and whole); falls back to
/// searching borrowed launcher folders (`sources::resolve`) only when `from` is
/// [`MinecraftFrom::Install`] and the public download is unavailable.
pub(super) fn prepare_minecraft_dir(
    request: &PrepareMinecraft<'_>,
    fetch: sources::Fetch,
    owner_download: MojangDownloader<'_>,
    log: &dyn Fn(String),
) -> Result<PathBuf, String> {
    if request.from == MinecraftFrom::Mojang {
        // Straight from Mojang (what is already there and whole is kept), without an account check.
        owner_download(request.pins, request.own, fetch, log)
            .into_result()
            .map_err(|e| e.trim_start_matches("\n  • ").to_string())?;
        return Ok(request.own.to_path_buf());
    }
    // Prefer Horizon's own hash-checked pinned store after a successful public download so a borrowed
    // launcher folder with a reissued version file or changed library build cannot break
    // preparation. Fall back to borrowed folders only when the public download is unavailable.
    match owner_download(request.pins, request.own, fetch, log) {
        MojangDownload::Ok => Ok(request.own.to_path_buf()),
        MojangDownload::Failed(e) => Err(e.trim_start_matches("\n  • ").to_string()),
        MojangDownload::Unavailable(refusal) => {
            let resolved = sources::resolve(
                request.chosen,
                request.pins,
                request.known,
                request.linked,
                request.whole,
                fetch,
                log,
            );
            if request.reused {
                Ok(assets_folder(
                    resolved,
                    request.chosen,
                    &request.pins.version,
                    log,
                ))
            } else {
                match resolved? {
                    sources::Resolved::Folder(dir) => Ok(dir),
                    sources::Resolved::NotFound(checked, incomplete) => {
                        Err(incomplete_or_not_found(
                            &request.pins.version,
                            &checked,
                            request.chosen,
                            incomplete,
                            &refusal,
                        ))
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mojang;
    use std::fs;

    /// A successful public download prepares from Horizon's own hash-checked pinned store instead of
    /// borrowing another launcher's folder (whose reissued version file may list a changed library
    /// build); when the public download is unavailable, preparation falls back to the borrowed folder.
    #[test]
    fn public_download_prepares_from_pinned_store_over_other_launcher() {
        let dir = tempfile::tempdir().unwrap();
        let write = |rel: &str, data: &[u8]| {
            let path = dir.path().join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, data).unwrap();
        };
        let client = b"fake 26.3 client jar";
        let pinned_freetype = b"lwjgl-freetype 3.4.3-mojang-2.14.0";
        let reissued_freetype = b"lwjgl-freetype 3.4.3-mojang-2.15.0";
        let asset_index = br#"{"objects":{}}"#;
        let pinned_lib_path =
            "org/lwjgl/lwjgl-freetype/3.4.3-mojang-2.14.0/lwjgl-freetype-3.4.3-mojang-2.14.0.jar";
        let manifest = serde_json::to_vec(&serde_json::json!({
            "id": "26.3",
            "downloads": {
                "client": {
                    "url": "https://example.test/client.jar",
                    "sha1": sources::sha1_hex(client),
                    "size": client.len(),
                }
            },
            "libraries": [{
                "name": "org.lwjgl:lwjgl-freetype:3.4.3-mojang-2.14.0",
                "downloads": {
                    "artifact": {
                        "path": pinned_lib_path,
                        "url": "https://example.test/freetype-2.14.0.jar",
                        "sha1": sources::sha1_hex(pinned_freetype),
                        "size": pinned_freetype.len(),
                    }
                }
            }],
            "assetIndex": {
                "id": "34",
                "url": "https://example.test/34.json",
                "sha1": sources::sha1_hex(asset_index),
                "size": asset_index.len(),
            }
        }))
        .unwrap();
        let manifest_sha1 = sources::sha1_hex(&manifest);
        let pins = sources::Pins::read(&serde_json::json!({ "minecraft": {
            "version": "26.3",
            "client_sha1": sources::sha1_hex(client),
            "manifest_sha1": manifest_sha1,
        }}))
        .unwrap();

        // Borrowed Modrinth App folder holding the matching client jar and a reissued freetype
        // library build (and lacking the pinned 2.14.0 build).
        let modrinth = dir.path().join("ModrinthApp");
        write("ModrinthApp/meta/versions/26.3/26.3.jar", client);
        write(
            "ModrinthApp/meta/versions/26.3/26.3.json",
            br#"{"id":"26.3","libraries":[{"name":"org.lwjgl:lwjgl-freetype:3.4.3-mojang-2.15.0"}]}"#,
        );
        write(
            "ModrinthApp/meta/libraries/org/lwjgl/lwjgl-freetype/3.4.3-mojang-2.15.0/lwjgl-freetype-3.4.3-mojang-2.15.0.jar",
            reissued_freetype,
        );
        write("ModrinthApp/meta/assets/indexes/34.json", asset_index);

        let manifest_url =
            format!("https://piston-meta.mojang.com/v1/packages/{manifest_sha1}/26.3.json");
        let fixture = std::collections::HashMap::from([
            (manifest_url, manifest.clone()),
            (
                "https://example.test/client.jar".to_string(),
                client.to_vec(),
            ),
            (
                "https://example.test/freetype-2.14.0.jar".to_string(),
                pinned_freetype.to_vec(),
            ),
            (
                "https://example.test/34.json".to_string(),
                asset_index.to_vec(),
            ),
        ]);
        let fetch = |url: &str| -> Result<Vec<u8>, String> {
            fixture
                .get(url)
                .cloned()
                .ok_or_else(|| format!("unexpected url: {url}"))
        };
        let log = |_: String| {};
        let own = dir.path().join("own");
        let linked = dir.path().join("linked");
        let imported = dir.path().join("imported");
        fs::create_dir_all(&imported).unwrap();
        let known = vec![
            ("Horizon's own download", own.clone()),
            ("Modrinth App", modrinth.clone()),
        ];

        // (a) Successful public download: populates and returns Horizon's own pinned store instead
        // of linking/borrowing the Modrinth App folder.
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let public_download =
            |pins: &sources::Pins, target: &Path, fetch: sources::Fetch, log: &dyn Fn(String)| {
                match mojang::download(pins, target, "linux", 1, fetch, &cancel, log) {
                    Ok(()) => MojangDownload::Ok,
                    Err(e) => MojangDownload::Failed(e),
                }
            };
        let chosen_dir = prepare_minecraft_dir(
            &PrepareMinecraft {
                chosen: &modrinth,
                own: &own,
                known: &known,
                linked: &linked,
                pins: &pins,
                whole: Some(&imported),
                reused: false,
                from: MinecraftFrom::Install,
            },
            &fetch,
            &public_download,
            &log,
        )
        .unwrap();
        assert_eq!(chosen_dir, own);
        assert!(
            !linked.exists(),
            "verified owner should not link the borrowed launcher folder"
        );
        assert_eq!(
            sources::sha1_file(&own.join("versions/26.3/26.3.json")).as_deref(),
            Some(manifest_sha1.as_str())
        );
        assert_eq!(
            sources::sha1_file(&own.join("libraries").join(pinned_lib_path)).as_deref(),
            Some(sources::sha1_hex(pinned_freetype).as_str())
        );

        // (b) Successful public download with reused game files still takes assets from `own`.
        let reused_dir = prepare_minecraft_dir(
            &PrepareMinecraft {
                chosen: &modrinth,
                own: &own,
                known: &known,
                linked: &linked,
                pins: &pins,
                whole: None,
                reused: true,
                from: MinecraftFrom::Install,
            },
            &fetch,
            &public_download,
            &log,
        )
        .unwrap();
        assert_eq!(reused_dir, own);

        // (c) Successful public download whose download fails returns that error instead of falling
        // back to the borrowed folder.
        let failed_download = |_: &sources::Pins, _: &Path, _: sources::Fetch, _: &dyn Fn(String)| {
            MojangDownload::Failed(
                "\n  • Horizon tried to download 26.3 from Mojang for Notch, but: network down"
                    .into(),
            )
        };
        let failed = prepare_minecraft_dir(
            &PrepareMinecraft {
                chosen: &modrinth,
                own: &own,
                known: &known,
                linked: &linked,
                pins: &pins,
                whole: Some(&imported),
                reused: false,
                from: MinecraftFrom::Install,
            },
            &fetch,
            &failed_download,
            &log,
        )
        .unwrap_err();
        assert!(failed.contains("network down"), "{failed}");
        assert!(!linked.exists());

        // (d) Unavailable public download (not signed in / offline): falls back to the borrowed folder.
        let own_empty = dir.path().join("own-empty");
        let known_no_own = vec![
            ("Horizon's own download", own_empty.clone()),
            ("Modrinth App", modrinth.clone()),
        ];
        let unavailable_download = |_: &sources::Pins, _: &Path, _: sources::Fetch, _: &dyn Fn(String)| {
            MojangDownload::Unavailable("\n  • Could not download 26.3 from Mojang.".into())
        };
        let fallback_dir = prepare_minecraft_dir(
            &PrepareMinecraft {
                chosen: &modrinth,
                own: &own_empty,
                known: &known_no_own,
                linked: &linked,
                pins: &pins,
                whole: Some(&imported),
                reused: false,
                from: MinecraftFrom::Install,
            },
            &fetch,
            &unavailable_download,
            &log,
        )
        .unwrap();
        assert_eq!(fallback_dir, linked);
        assert!(linked.join("versions/26.3/26.3.jar").is_file());

        // (e) Unavailable public download and no folder has the version: returns not-found with the refusal.
        let empty = dir.path().join("empty");
        fs::create_dir_all(&empty).unwrap();
        let not_found = prepare_minecraft_dir(
            &PrepareMinecraft {
                chosen: &empty,
                own: &own_empty,
                known: &[],
                linked: &dir.path().join("linked-empty"),
                pins: &pins,
                whole: Some(&imported),
                reused: false,
                from: MinecraftFrom::Install,
            },
            &fetch,
            &unavailable_download,
            &log,
        )
        .unwrap_err();
        assert!(
            not_found.contains("Minecraft 26.3 was not found"),
            "{not_found}"
        );
        assert!(
            not_found.contains("Could not download 26.3 from Mojang."),
            "{not_found}"
        );
    }
}
