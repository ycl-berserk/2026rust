use super::*;
use sha2::{Digest, Sha256};
use std::io::{ErrorKind, Write};

#[derive(Deserialize)]
pub(crate) struct FilePatch {
    pub expected_sha256: String,
    pub result_sha256: String,
    pub patch: tcanvas_core::TextPatch,
}

fn file_hash(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

#[derive(Serialize, Deserialize)]
struct RecentRoom {
    token: String,
    file: PathBuf,
}

#[derive(Default, Serialize, Deserialize)]
pub struct RecentRooms(Vec<RecentRoom>);

impl RecentRooms {
    fn read(dir: &Path) -> Self {
        fs::read(dir.join(".tcanvas-recent.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn select(
        dir: &Path,
        token: Option<String>,
        file: Option<PathBuf>,
    ) -> Result<(String, Option<PathBuf>), BackendError> {
        if let Some(room) = token {
            // A recent room may have originally been opened with a custom file.
            // An explicit path or an existing default always takes precedence.
            if file.is_none()
                && !dir
                    .join(tcanvas_core::default_room_file(&room))
                    .try_exists()?
            {
                if let Some(previous) = Self::read(dir)
                    .0
                    .into_iter()
                    .find(|entry| entry.token == room && entry.file.is_file())
                {
                    return Ok((room, Some(previous.file)));
                }
            }
            return Ok((room, file));
        }
        if let Some(path) = file {
            let room = if path.exists() {
                tcanvas_core::load_state(&path)?.room_name
            } else {
                "rust-p2p".into()
            };
            return Ok((room, Some(path)));
        }
        if let Some(last) = Self::read(dir)
            .0
            .into_iter()
            .find(|entry| entry.file.is_file())
        {
            return Ok((last.token, Some(last.file)));
        }
        Ok(("rust-p2p".into(), None))
    }

    pub(super) fn record(dir: &Path, token: &str, file: &Path) -> Vec<String> {
        let mut recent = Self::read(dir);
        recent.0.retain(|old| old.token != token);
        recent.0.insert(
            0,
            RecentRoom {
                token: token.into(),
                file: std::path::absolute(file).unwrap_or_else(|_| file.to_owned()),
            },
        );
        recent.0.truncate(10);
        if let Err(e) = write_json(&dir.join(".tcanvas-recent.json"), &recent) {
            eprintln!("Failed to update recent rooms: {e}");
        }
        recent.0.into_iter().map(|r| r.token).collect()
    }
}

// Desktop-only metadata stays outside the wire-format canvas. No live ID or
// process handle can be restored from this file.
#[derive(Serialize, Deserialize, Default)]
pub(super) struct Meta {
    room: String,
    pub(super) chat: Vec<RoomChatMessage>,
    pub(super) exited: HashSet<Uuid>,
}

fn meta_path(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(if file.extension().is_some_and(|e| e == "tcanvas") {
        ".meta.json"
    } else {
        ".tcanvas.meta.json"
    });
    PathBuf::from(name)
}

pub(super) fn read_meta(path: &Path, token: &str) -> Result<Meta, BackendError> {
    if !path.is_file() {
        return Ok(Meta::default());
    }
    match fs::read(meta_path(path)) {
        Ok(data) => {
            let meta: Meta = serde_json::from_slice(&data)?;
            if meta.room == token {
                Ok(meta)
            } else {
                Ok(Meta::default())
            }
        }
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(Meta::default()),
        Err(err) => Err(err.into()),
    }
}

fn write_json(file: &Path, value: &impl Serialize) -> Result<(), BackendError> {
    let bytes = serde_json::to_vec(value)?;
    if fs::read(file).is_ok_and(|data| data == bytes) {
        return Ok(());
    }
    replace_file(file, &bytes)?;
    Ok(())
}

fn replace_file(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_file_name(format!(".{}.tcanvas.tmp", Uuid::new_v4()));
    let mut out = fs::File::create_new(&tmp)?;
    let result = (|| {
        if let Ok(meta) = fs::metadata(path) {
            out.set_permissions(meta.permissions())?;
        }
        out.write_all(data)?;
        out.sync_all()?;
        drop(out);
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

impl RoomChatMessage {
    pub(super) fn wire(&self) -> Option<WireMessage> {
        Some(WireMessage::ChatMessage {
            id: self.id.parse().ok()?,
            sender_id: self.sender_id.clone(),
            sender_name: self.sender_name.clone(),
            sender_color: self.sender_color.clone(),
            body: self.body.clone(),
            sent_at_ms: self.sent_at_ms,
        })
    }
}

impl WorkspaceBackend {
    /// Serialize manual saves, the timer and shutdown. Clearing dirty before
    /// cloning preserves edits arriving during an in-flight save.
    pub async fn save_room_now(&self) -> Result<(), BackendError> {
        let _lock = self.save_lock.lock().await;
        self.dirty.store(false, Ordering::Release);
        let result = self.save_snapshot().await;
        if result.is_err() {
            self.mark_dirty();
        }
        let mut previous = self.save_error.write().await;
        let error = result.as_ref().err().map(ToString::to_string);
        if *previous != error {
            if let Some(e) = &error {
                eprintln!("Room save failed, will retry: {e}");
            }
            *previous = error.clone();
            let _ = self.events_tx.send(BackendEvent::RoomSave {
                ok: error.is_none(),
                error,
            });
        }
        result
    }

    async fn save_snapshot(&self) -> Result<(), BackendError> {
        let state = self.state.read().await.clone();
        let path = self.room_file.clone();
        let meta = Meta {
            room: self.room_token.clone(),
            chat: self.chat_history.read().await.clone(),
            exited: self.exited.lock().map_err(|_| BackendError::Lock)?.clone(),
        };
        tokio::task::spawn_blocking(move || -> Result<(), BackendError> {
            save_atomic(&path, &state)?;
            write_json(&meta_path(&path), &meta)
        })
        .await
        .map_err(|_| BackendError::Lock)?
    }

    /// The browser supplies the exact revision it last read from this mount.
    pub async fn write_local_file(
        &self,
        raw_path: &str,
        content: String,
        expected: Option<String>,
    ) -> Result<String, BackendError> {
        self.write_checked(raw_path, move |normalized| {
            if normalized == Some(&content) {
                return Ok(None);
            }
            if normalized != expected.as_deref() {
                return Err(BackendError::Conflict(
                    "file has changed on disk, reload or save a copy".into(),
                ));
            }
            Ok(Some(content))
        })
        .await
    }

    pub(crate) async fn patch_local_file(
        &self,
        raw_path: &str,
        delta: FilePatch,
    ) -> Result<String, BackendError> {
        self.write_checked(raw_path, move |normalized| {
            let conflict = || BackendError::Conflict("file changed or invalid file patch".into());
            let current = normalized.ok_or_else(conflict)?;
            let before = file_hash(current);
            // A lost HTTP response can cause an otherwise valid save to be retried.
            if before == delta.result_sha256 {
                return Ok(None);
            }
            if before != delta.expected_sha256 {
                return Err(conflict());
            }
            let content = delta.patch.apply(current).ok_or_else(conflict)?;
            if file_hash(&content) != delta.result_sha256 {
                return Err(conflict());
            }
            Ok(Some(content))
        })
        .await
    }

    async fn write_checked(
        &self,
        raw_path: &str,
        edit: impl FnOnce(Option<&str>) -> Result<Option<String>, BackendError> + Send + 'static,
    ) -> Result<String, BackendError> {
        let _lock = self.file_lock.lock().await;
        let path = self.resolve_path(raw_path);
        let display = path
            .strip_prefix(&self.workspace_dir)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        tokio::task::spawn_blocking(move || -> Result<(), BackendError> {
            let current = match fs::read_to_string(&path) {
                Ok(text) => Some(text),
                Err(e) if e.kind() == ErrorKind::NotFound => None,
                Err(e) => return Err(e.into()),
            };
            let normalized = current.as_ref().map(|text| text.replace("\r\n", "\n"));
            let Some(content) = edit(normalized.as_deref())? else {
                return Ok(());
            };
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let output = if current.is_some_and(|text| text.contains("\r\n")) {
                content.replace("\r\n", "\n").replace('\n', "\r\n")
            } else {
                content
            };
            replace_file(&path, output.as_bytes())?;
            Ok(())
        })
        .await
        .map_err(|_| BackendError::Lock)??;
        Ok(display)
    }
}
