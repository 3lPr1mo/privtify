use uuid::Uuid;

use crate::domain::model::error::DomainError;

#[derive(Debug, Clone, PartialEq)]
struct Song {
    id: Uuid,
    title: String,
    artist: String,
    duration_secs: u32,
    s3_key: String,
    uploaded: bool,
}

impl Song {
    /// Creates a new song, validating its data.
    /// The audio is not uploaded yet, so `uploaded` is false.
    pub fn new(title: &str, artist: &str, duration_secs: u32) -> Result<Self, DomainError> {
        let title = title.trim();
        let artist = artist.trim();

        if title.is_empty() {
            return Err(DomainError::EmptyTitle)
        }

        if artist.is_empty() {
            return Err(DomainError::EmptyArtist)
        }

        if duration_secs <= 0 {
            return Err(DomainError::InvalidDuration)
        }

        let id = Uuid::new_v4();

        Ok(Self {
            id,
            title: title.to_owned(),
            artist: artist.to_owned(),
            duration_secs,
            s3_key: format!("songs/{id}"),
            uploaded: false
        })
    }

    /// Rebuilds a song from data that is already stored.
    /// It does not validate again: only the persistence adapters use it.
    pub fn restore(
        id: Uuid,
        title: String,
        artist: String,
        duration_secs: u32,
        s3_key: String,
        uploaded: bool,
    ) -> Self {
        Self {
            id,
            title,
            artist,
            duration_secs,
            s3_key,
            uploaded,
        }
    }

    pub fn mark_uploaded(&mut self) {
        self.uploaded = true;
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn artist(&self) -> &str {
        &self.artist
    }

    pub fn duration_secs(&self) -> u32 {
        self.duration_secs
    }

    pub fn s3_key(&self) -> &str {
        &self.s3_key
    }

    pub fn is_uploaded(&self) -> bool {
        self.uploaded
    }
}
