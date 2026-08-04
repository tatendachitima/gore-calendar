//! CalendarProvider abstraction. See DESIGN AND IMPLEMENTATION PLAN.md §3.
//!
//! Every integration (Obsidian, Notion, Google, Outlook, CalDAV, Simkl,
//! MusicBrainz) implements this trait, so the aggregator and MCP server
//! never special-case a provider by name. Only the trait + registry + a
//! `ManualProvider` (backed by the Phase 0 `tasks` module) are real here.
//! The rest are stubs marking Phase 3-6 extension points -- see the
//! `todo!()` bodies and the module-level doc comment on each.

use crate::models::{NewScheduleItem, ProviderCapabilities, ProviderError, ScheduleItem, ScheduleItemPatch};
use async_trait::async_trait;
use std::collections::HashMap;

#[async_trait]
pub trait CalendarProvider: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn capabilities(&self) -> ProviderCapabilities;

    async fn sync(&self) -> Result<Vec<ScheduleItem>, ProviderError>;
    async fn create_item(&self, item: NewScheduleItem) -> Result<ScheduleItem, ProviderError>;
    async fn update_item(&self, id: &str, patch: ScheduleItemPatch) -> Result<ScheduleItem, ProviderError>;
    async fn delete_item(&self, id: &str) -> Result<(), ProviderError>;
}

#[derive(Default)]
pub struct ProviderRegistry {
    providers: HashMap<&'static str, Box<dyn CalendarProvider>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, provider: Box<dyn CalendarProvider>) {
        self.providers.insert(provider.id(), provider);
    }

    pub fn get(&self, id: &str) -> Option<&dyn CalendarProvider> {
        self.providers.get(id).map(|b| b.as_ref())
    }

    pub fn all(&self) -> impl Iterator<Item = &dyn CalendarProvider> {
        self.providers.values().map(|b| b.as_ref())
    }
}

/// Fans out `sync()` across every registered provider and concatenates the
/// results. A real `ScheduleAggregator` would filter by date range at the
/// SQL layer after each provider's sync writes into its own table (`task`,
/// `calendar_event`, etc.) -- this is the in-memory version for providers
/// that haven't been wired to persist yet.
pub async fn sync_all(registry: &ProviderRegistry) -> Vec<(&'static str, Result<Vec<ScheduleItem>, ProviderError>)> {
    let mut results = Vec::new();
    for provider in registry.all() {
        results.push((provider.id(), provider.sync().await));
    }
    results
}

// ---------------------------------------------------------------------
// Phase 3-6 stubs. Each one implements CalendarProvider so the shape is
// pinned down now, per DESIGN AND IMPLEMENTATION PLAN.md §7-10, even
// though the HTTP/OAuth plumbing behind them isn't written yet. Wire these
// up one at a time, in roadmap order, not all at once.
// ---------------------------------------------------------------------

pub mod notion {
    //! Phase 5. See design doc §7: OAuth 2.0, redirect `solstice://notion/callback`,
    //! `Notion-Version: 2022-06-28`, per-database property mapper.
    use super::*;

    pub struct NotionProvider;

    #[async_trait]
    impl CalendarProvider for NotionProvider {
        fn id(&self) -> &'static str { "notion" }
        fn display_name(&self) -> &'static str { "Notion" }
        fn capabilities(&self) -> ProviderCapabilities { ProviderCapabilities::TWO_WAY }

        async fn sync(&self) -> Result<Vec<ScheduleItem>, ProviderError> {
            todo!("Phase 5: poll /v1/databases/{{id}}/query for each tracked database")
        }
        async fn create_item(&self, _item: NewScheduleItem) -> Result<ScheduleItem, ProviderError> {
            todo!("Phase 5: POST /v1/pages")
        }
        async fn update_item(&self, _id: &str, _patch: ScheduleItemPatch) -> Result<ScheduleItem, ProviderError> {
            todo!("Phase 5: PATCH /v1/pages/{{id}}")
        }
        async fn delete_item(&self, _id: &str) -> Result<(), ProviderError> {
            todo!("Phase 5: archive the page via PATCH /v1/pages/{{id}} {{archived: true}}")
        }
    }
}

pub mod caldav {
    //! Phase 3. See design doc §8: generic CalDAV PROPFIND/REPORT, covers
    //! Fastmail/iCloud/Nextcloud/Radicale and Google/Outlook's CalDAV endpoints.
    use super::*;

    pub struct CalDavProvider {
        pub account_id: String,
    }

    #[async_trait]
    impl CalendarProvider for CalDavProvider {
        fn id(&self) -> &'static str { "caldav" }
        fn display_name(&self) -> &'static str { "CalDAV Calendar" }
        fn capabilities(&self) -> ProviderCapabilities { ProviderCapabilities::TWO_WAY }

        async fn sync(&self) -> Result<Vec<ScheduleItem>, ProviderError> {
            todo!("Phase 3: REPORT calendar-query against the account's CalDAV URL")
        }
        async fn create_item(&self, _item: NewScheduleItem) -> Result<ScheduleItem, ProviderError> {
            todo!("Phase 3: PUT a new .ics object")
        }
        async fn update_item(&self, _id: &str, _patch: ScheduleItemPatch) -> Result<ScheduleItem, ProviderError> {
            todo!("Phase 3: PUT the updated .ics object with If-Match on ETag")
        }
        async fn delete_item(&self, _id: &str) -> Result<(), ProviderError> {
            todo!("Phase 3: DELETE the .ics object")
        }
    }
}

pub mod simkl {
    //! Phase 6. See design doc §9: OAuth 2.0, watchlist + episode endpoints,
    //! read-only release markers.
    use super::*;

    pub struct SimklProvider;

    #[async_trait]
    impl CalendarProvider for SimklProvider {
        fn id(&self) -> &'static str { "simkl" }
        fn display_name(&self) -> &'static str { "Simkl" }
        fn capabilities(&self) -> ProviderCapabilities { ProviderCapabilities::READ_ONLY }

        async fn sync(&self) -> Result<Vec<ScheduleItem>, ProviderError> {
            todo!("Phase 6: GET /sync/all-items/ then /movies|tv|anime/{{id}}/episodes")
        }
        async fn create_item(&self, _item: NewScheduleItem) -> Result<ScheduleItem, ProviderError> {
            Err(ProviderError::Unsupported)
        }
        async fn update_item(&self, _id: &str, _patch: ScheduleItemPatch) -> Result<ScheduleItem, ProviderError> {
            Err(ProviderError::Unsupported)
        }
        async fn delete_item(&self, _id: &str) -> Result<(), ProviderError> {
            Err(ProviderError::Unsupported)
        }
    }
}

pub mod musicbrainz {
    //! Phase 6. See design doc §10: no API key, 1 req/sec, swappable via
    //! `MusicReleaseProvider` if you want Last.fm/Spotify later.
    use super::*;

    pub struct MusicBrainzProvider {
        pub followed_artist_mbids: Vec<String>,
    }

    #[async_trait]
    impl CalendarProvider for MusicBrainzProvider {
        fn id(&self) -> &'static str { "musicbrainz" }
        fn display_name(&self) -> &'static str { "Music Releases" }
        fn capabilities(&self) -> ProviderCapabilities { ProviderCapabilities::READ_ONLY }

        async fn sync(&self) -> Result<Vec<ScheduleItem>, ProviderError> {
            todo!("Phase 6: GET /ws/2/release?artist={{mbid}}&status=official&fmt=json per followed artist")
        }
        async fn create_item(&self, _item: NewScheduleItem) -> Result<ScheduleItem, ProviderError> {
            Err(ProviderError::Unsupported)
        }
        async fn update_item(&self, _id: &str, _patch: ScheduleItemPatch) -> Result<ScheduleItem, ProviderError> {
            Err(ProviderError::Unsupported)
        }
        async fn delete_item(&self, _id: &str) -> Result<(), ProviderError> {
            Err(ProviderError::Unsupported)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DummyProvider;

    #[async_trait]
    impl CalendarProvider for DummyProvider {
        fn id(&self) -> &'static str { "dummy" }
        fn display_name(&self) -> &'static str { "Dummy" }
        fn capabilities(&self) -> ProviderCapabilities { ProviderCapabilities::READ_ONLY }
        async fn sync(&self) -> Result<Vec<ScheduleItem>, ProviderError> { Ok(vec![]) }
        async fn create_item(&self, _item: NewScheduleItem) -> Result<ScheduleItem, ProviderError> { Err(ProviderError::Unsupported) }
        async fn update_item(&self, _id: &str, _patch: ScheduleItemPatch) -> Result<ScheduleItem, ProviderError> { Err(ProviderError::Unsupported) }
        async fn delete_item(&self, _id: &str) -> Result<(), ProviderError> { Err(ProviderError::Unsupported) }
    }

    #[tokio::test]
    async fn registry_registers_and_looks_up_by_id() {
        let mut registry = ProviderRegistry::new();
        registry.register(Box::new(DummyProvider));
        assert!(registry.get("dummy").is_some());
        assert!(registry.get("nonexistent").is_none());

        let results = sync_all(&registry).await;
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].0, "dummy");
    }
}
