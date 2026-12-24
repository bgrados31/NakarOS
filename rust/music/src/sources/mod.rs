//! Common music source interface and registry with fault isolation.

pub mod line;
pub mod local;
pub mod podcast;
pub mod radio;

use crate::model::{
    CollectionDetail, ErrorSource, Failure, SearchBlock, SourceState, Track, failure,
};
use anyhow::Result;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// Audio stream ready to hand to GStreamer.
#[derive(Debug, Clone)]
pub struct ResolvedStream {
    pub uri: String,
    pub headers: HashMap<String, String>,
    pub expires_at: Option<Instant>,
    pub dur_ms: Option<u64>,
    pub live: bool,
}

/// Contract implemented by each music source (local, online, radio, podcasts, or future ones).
pub trait Source: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;

    fn state(&self) -> SourceState;

    fn search(&self, query: &str, limit: usize, cancel: Option<&AtomicBool>)
    -> Result<SearchBlock>;

    fn resolve_stream(
        &self,
        track: &Track,
        force_refresh: bool,
        cancel: Option<&AtomicBool>,
    ) -> Result<ResolvedStream>;

    fn open_files(
        &self,
        _kind: &str,
        _id: &str,
        _uri: &str,
        _cancel: Option<&AtomicBool>,
    ) -> Result<CollectionDetail> {
        Err(failure(
            "unavailable",
            nakar_language::t("This source can't open that collection"),
        ))
    }

    fn related(
        &self,
        _track: &Track,
        _limit: usize,
        _cancel: Option<&AtomicBool>,
    ) -> Result<Vec<Track>> {
        Ok(Vec::new())
    }
}

/// Central source registry. Each operation isolates failures per provider.
pub struct SourcesRegistry {
    pub local: Arc<local::SourceLocal>,
    pub line: Arc<line::LineSource>,
    pub radio: Arc<radio::SourceRadio>,
    pub podcast: Arc<podcast::SourcePodcast>,
    all: Vec<Arc<dyn Source>>,
    last_errors: Mutex<HashMap<String, ErrorSource>>,
}

impl SourcesRegistry {
    pub fn new(
        local: Arc<local::SourceLocal>,
        line: Arc<line::LineSource>,
        radio: Arc<radio::SourceRadio>,
        podcast: Arc<podcast::SourcePodcast>,
    ) -> Arc<Self> {
        let all: Vec<Arc<dyn Source>> =
            vec![local.clone(), line.clone(), radio.clone(), podcast.clone()];
        Arc::new(Self {
            local,
            line,
            radio,
            podcast,
            all,
            last_errors: Mutex::new(HashMap::new()),
        })
    }

    pub fn obtain(&self, id: &str) -> Option<Arc<dyn Source>> {
        self.all.iter().find(|f| f.id() == id).cloned()
    }

    pub fn register_error(&self, source: &str, err: Option<ErrorSource>) {
        if let Ok(mut g) = self.last_errors.lock() {
            match err {
                Some(e) => {
                    g.insert(source.to_string(), e);
                }
                None => {
                    g.remove(source);
                }
            }
        }
    }

    pub fn states(&self) -> Vec<SourceState> {
        let errs = self.last_errors.lock().ok();
        self.all
            .iter()
            .map(|f| {
                let mut st = f.state();
                if let Some(ref map) = errs
                    && let Some(e) = map.get(f.id())
                {
                    st.ok = false;
                    st.code = Some(e.code.clone());
                    st.detail = e.error.clone();
                }
                st
            })
            .collect()
    }

    /// Searches in parallel across all selected sources and calls `on_block` as each arrives.
    pub fn search_in_all(
        &self,
        query: &str,
        filter: Option<&[String]>,
        limit: usize,
        cancel: Option<&Arc<AtomicBool>>,
        mut on_block: impl FnMut(SearchBlock),
    ) -> Vec<ErrorSource> {
        let chosen: Vec<Arc<dyn Source>> = self
            .all
            .iter()
            .filter(|f| {
                filter.is_none_or(|list| list.is_empty() || list.iter().any(|x| x == f.id()))
            })
            .cloned()
            .collect();

        let (tx, rx) = std::sync::mpsc::channel::<SearchBlock>();
        let q = query.to_string();
        for f in chosen {
            let tx = tx.clone();
            let q = q.clone();
            let cancel_c = cancel.cloned();
            let errs_id = f.id().to_string();
            thread::spawn(move || {
                let res = f.search(&q, limit, cancel_c.as_deref());
                let block = match res {
                    Ok(b) => b,
                    Err(e) => SearchBlock {
                        source: errs_id.clone(),
                        error: Some(error_de_anyhow(&errs_id, &e)),
                        ..Default::default()
                    },
                };
                let _ = tx.send(block);
            });
        }
        drop(tx);

        let mut failures = Vec::new();
        while let Ok(b) = rx.recv() {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                break;
            }
            if let Some(ref e) = b.error {
                self.register_error(&b.source, Some(e.clone()));
                failures.push(e.clone());
            } else {
                self.register_error(&b.source, None);
            }
            on_block(b);
        }
        failures
    }

    pub fn resolve_stream(
        &self,
        track: &Track,
        force_refresh: bool,
        cancel: Option<&AtomicBool>,
    ) -> Result<ResolvedStream> {
        let f = self.obtain(&track.source).ok_or_else(|| {
            failure(
                "source",
                nakar_language::tr!("Unknown source: {name}", name = track.source),
            )
        })?;
        let res = f.resolve_stream(track, force_refresh, cancel);
        match &res {
            Ok(_) => self.register_error(f.id(), None),
            Err(e) => self.register_error(f.id(), Some(error_de_anyhow(f.id(), e))),
        }
        res
    }
}

pub fn error_de_anyhow(source: &str, e: &anyhow::Error) -> ErrorSource {
    if let Some(f) = e.downcast_ref::<Failure>() {
        ErrorSource {
            source: source.to_string(),
            code: f.0.to_string(),
            error: f.1.clone(),
        }
    } else {
        ErrorSource {
            source: source.to_string(),
            code: "source".to_string(),
            error: e.to_string(),
        }
    }
}

/// Converts a local path to a properly encoded `file://...` URI for GStreamer.
pub fn path_to_file_uri(path: &str) -> String {
    if path.contains("://") {
        return path.to_string();
    }
    const SET: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS
        .add(b' ')
        .add(b'"')
        .add(b'#')
        .add(b'%')
        .add(b'?')
        .add(b'[')
        .add(b']');
    format!(
        "file://{}",
        percent_encoding::utf8_percent_encode(path, SET)
    )
}

pub const CACHE_TTL_SEARCH: Duration = Duration::from_secs(180);
pub const CACHE_TTL_COLLECTION: Duration = Duration::from_secs(600);
