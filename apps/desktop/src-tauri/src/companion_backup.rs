//! Snapshot and restore companion themes into local checksummed backups.
//! Does not touch the official PS4 home screen or system software.

use ps4studio_backups as bk;
use ps4studio_console_adapters::companion::Client;
use ps4studio_core::db;
use ps4studio_core::paths;
use std::collections::HashSet;
use std::path::PathBuf;

const ACTIVE: &str = "config:active_theme";

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn root() -> Result<PathBuf, String> {
    Ok(paths::data_dir()
        .ok_or("no data directory")?
        .join("backups"))
}

/// Pull every companion theme + active_theme into a local backup.
pub async fn snapshot(client: &mut Client, label: &str) -> Result<bk::Manifest, String> {
    let listed = client.list_themes().await.map_err(err)?;
    let mut items = Vec::with_capacity(listed.len() + 1);
    for (id, _) in listed {
        let json = client.get_theme(&id).await.map_err(err)?;
        items.push(bk::NewItem {
            category: bk::Category::CompanionTheme,
            original: id,
            data: json.into_bytes(),
        });
    }
    let active = client
        .get_config("active_theme")
        .await
        .map_err(err)?
        .unwrap_or_default();
    items.push(bk::NewItem {
        category: bk::Category::CompanionTheme,
        original: ACTIVE.into(),
        data: active.into_bytes(),
    });
    bk::create(&root()?, label, items, db::now()).map_err(err)
}

pub fn is_companion_snapshot(m: &bk::Manifest) -> bool {
    m.items
        .iter()
        .any(|i| i.category == bk::Category::CompanionTheme)
}

/// Replace companion themes with the snapshot. Deletes themes not in the snapshot.
pub async fn restore(client: &mut Client, backup_id: &str) -> Result<String, String> {
    let root = root()?;
    let report = bk::verify(&root, backup_id).map_err(err)?;
    if !report.ok {
        return Err("That backup failed verification and will not be restored.".into());
    }
    let m = bk::load(&root, backup_id).map_err(err)?;
    if !is_companion_snapshot(&m) {
        return Err("That backup is not a companion theme snapshot.".into());
    }

    let mut theme_ids = HashSet::new();
    let mut active: Option<String> = None;
    let mut put = 0usize;

    for (i, item) in m.items.iter().enumerate() {
        if item.category != bk::Category::CompanionTheme {
            continue;
        }
        let data = bk::read_item(&root, backup_id, i).map_err(err)?;
        if item.original == ACTIVE {
            active = Some(String::from_utf8(data).map_err(|_| "active theme is not valid text.")?);
            continue;
        }
        let json = String::from_utf8(data).map_err(|_| "Theme is not valid text.")?;
        client.put_theme(&item.original, &json).await.map_err(err)?;
        theme_ids.insert(item.original.clone());
        put += 1;
    }

    if let Some(v) = active {
        client.set_config("active_theme", &v).await.map_err(err)?;
    }

    let current = client.list_themes().await.map_err(err)?;
    let mut deleted = 0usize;
    for (id, _) in current {
        if !theme_ids.contains(&id) {
            client.delete_theme(&id).await.map_err(err)?;
            deleted += 1;
        }
    }

    Ok(format!(
        "Restored {put} companion theme(s), removed {deleted} extra(s). Companion themes only — not the official PS4 home screen."
    ))
}
