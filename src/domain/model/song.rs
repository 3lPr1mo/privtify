struct Song {
    id: uuid::Uuid,
    name: String,
    author: String
}

struct SongMetadata {
    author: String,
    duration: u32,
    weight: u32,
}
