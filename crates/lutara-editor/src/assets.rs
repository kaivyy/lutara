//! Application-owned asset provider, bounded LRU thumbnail cache, and asset browser state.
//!
//! Keeps PNG/JPEG/WebP/SVG external decoders strictly outside Lutara's dependency graph
//! until separately approved; applications supply validated [`RgbaImage`] pixels.
use std::collections::HashMap;
use std::io;

use lutara_core::{Filter, ImageFit, Rect, RgbaImage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetKind {
    Image,
    Texture,
    Mesh,
    Material,
    Audio,
    Timeline,
    Graph,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetMeta {
    pub id: u64,
    pub revision: u64,
    pub name: String,
    pub kind: AssetKind,
    pub dimensions: Option<[u32; 2]>,
    pub bytes: u64,
}

/// Application-owned asset loader producing bounded RGBA8 pixels on demand.
pub trait AssetProvider {
    fn load_rgba(&mut self, asset_id: u64, revision: u64) -> io::Result<RgbaImage>;
}

struct CacheEntry {
    revision: u64,
    size: [u32; 2],
    image: RgbaImage,
    bytes: usize,
    tick: u64,
}

/// Bounded, revision-aware LRU thumbnail cache (default `4 MiB` max payload).
pub struct ThumbnailCache {
    max_bytes: usize,
    used_bytes: usize,
    tick: u64,
    entries: HashMap<u64, CacheEntry>,
    pub loads: u64,
    pub hits: u64,
    pub evictions: u64,
}

impl Default for ThumbnailCache {
    fn default() -> Self {
        Self::new(4 * 1024 * 1024)
    }
}

impl ThumbnailCache {
    pub fn new(max_bytes: usize) -> Self {
        Self {
            max_bytes: max_bytes.clamp(64 * 1024, 16 * 1024 * 1024),
            used_bytes: 0,
            tick: 0,
            entries: HashMap::new(),
            loads: 0,
            hits: 0,
            evictions: 0,
        }
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn invalidate(&mut self, asset_id: u64) {
        if let Some(old) = self.entries.remove(&asset_id) {
            self.used_bytes = self.used_bytes.saturating_sub(old.bytes);
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.used_bytes = 0;
    }

    /// Fetch or lazily fit a thumbnail (`<= 256x256`) with automatic LRU eviction.
    pub fn get_or_load(
        &mut self,
        asset_id: u64,
        revision: u64,
        thumb_size: [u32; 2],
        provider: &mut impl AssetProvider,
    ) -> io::Result<&RgbaImage> {
        if thumb_size[0] == 0 || thumb_size[1] == 0 || thumb_size[0] > 256 || thumb_size[1] > 256 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "thumbnail dimensions must be in 1..=256",
            ));
        }
        self.tick = self.tick.wrapping_add(1);
        let hit = self
            .entries
            .get(&asset_id)
            .is_some_and(|e| e.revision == revision && e.size == thumb_size);
        if hit {
            self.hits += 1;
            let entry = self.entries.get_mut(&asset_id).unwrap();
            entry.tick = self.tick;
            return Ok(&entry.image);
        }
        let raw = provider.load_rgba(asset_id, revision)?;
        let (rw, rh) = raw.dimensions();
        let fitted = raw.fitted(
            Rect::new(0, 0, rw as i32, rh as i32),
            thumb_size,
            ImageFit::Cover,
            Filter::Linear,
        )?;
        let bytes = fitted.byte_len();
        self.invalidate(asset_id);
        while self.used_bytes.saturating_add(bytes) > self.max_bytes && !self.entries.is_empty() {
            if let Some((&oldest_id, _)) = self.entries.iter().min_by_key(|(_, e)| e.tick) {
                self.invalidate(oldest_id);
                self.evictions += 1;
            } else {
                break;
            }
        }
        self.loads += 1;
        self.used_bytes = self.used_bytes.saturating_add(bytes);
        self.entries.insert(
            asset_id,
            CacheEntry {
                revision,
                size: thumb_size,
                image: fitted,
                bytes,
                tick: self.tick,
            },
        );
        Ok(&self.entries.get(&asset_id).unwrap().image)
    }
}

#[derive(Clone, Debug, Default)]
pub struct AssetBrowserState {
    pub query: String,
    pub filter_kind: Option<AssetKind>,
    pub selected: Option<u64>,
}

impl AssetBrowserState {
    pub fn visible<'a>(&self, assets: &'a [AssetMeta]) -> Vec<&'a AssetMeta> {
        self.matches(assets).collect()
    }

    /// Stream matches without allocating an index of the whole collection.
    /// Apply skip/take for a viewport. Searching still scans preceding records.
    pub fn matches<'a>(
        &self,
        assets: &'a [AssetMeta],
    ) -> impl Iterator<Item = &'a AssetMeta> + use<'a> {
        let kind = self.filter_kind;
        let q = self.query.trim().to_lowercase();
        assets.iter().filter(move |a| {
            kind.is_none_or(|k| a.kind == k) && (q.is_empty() || a.name.to_lowercase().contains(&q))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestAssets;
    impl AssetProvider for TestAssets {
        fn load_rgba(&mut self, asset_id: u64, revision: u64) -> io::Result<RgbaImage> {
            let v = ((asset_id + revision) % 255) as u8;
            RgbaImage::new(8, 8, &[v; 8 * 8 * 4])
        }
    }

    #[test]
    fn thumbnail_cache_bounds_eviction_and_revision_invalidation() {
        // 64 KiB budget fits at most 4 thumbnails of 64x64 (16 KiB each).
        let mut cache = ThumbnailCache::new(64 * 1024);
        let mut prov = TestAssets;
        for id in 1..=6 {
            let img = cache.get_or_load(id, 1, [64, 64], &mut prov).unwrap();
            assert_eq!(img.dimensions(), (64, 64));
        }
        assert!(cache.used_bytes() <= 64 * 1024);
        assert_eq!(cache.len(), 4);
        assert_eq!(cache.evictions, 2);
        // Repeat access hits cache without reload.
        let before_loads = cache.loads;
        cache.get_or_load(6, 1, [64, 64], &mut prov).unwrap();
        assert_eq!(cache.loads, before_loads);
        assert_eq!(cache.hits, 1);
        // Revision bump reloads cleanly.
        cache.get_or_load(6, 2, [64, 64], &mut prov).unwrap();
        assert_eq!(cache.loads, before_loads + 1);
        cache.clear();
        assert_eq!(cache.used_bytes(), 0);
    }
}
