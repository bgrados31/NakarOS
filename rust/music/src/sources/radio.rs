//! Internet radio source via Radio Browser (by country, language, and style).

use super::{ResolvedStream, Source};
use crate::model::{SearchBlock, SourceState, Track, failure};
use crate::network::NetworkManager;
use anyhow::Result;
use nakar_language::t;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::{Deserialize, Serialize};
use serde_json::Value as V;
use std::collections::HashMap;
use std::env;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

const DEFAULT_MIRRORS: &[&str] = &[
    "https://de1.api.radio-browser.info",
    "https://at1.api.radio-browser.info",
    "https://nl1.api.radio-browser.info",
];
const PAUSE_RADIO: Duration = Duration::from_millis(200);
const TTL_RADIO: Duration = Duration::from_secs(300);
const TTL_FACETS: Duration = Duration::from_secs(3600);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FacetRadio {
    pub name: String,
    pub count: u64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub code: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FacetsRadio {
    pub countries: Vec<FacetRadio>,
    pub languages: Vec<FacetRadio>,
    pub tags: Vec<FacetRadio>,
}

pub struct SourceRadio {
    net: Arc<NetworkManager>,
    bases: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct FilterRadio<'a> {
    pub q: &'a str,
    pub country: &'a str,
    pub language: &'a str,
    pub tag: &'a str,
    pub order: &'a str,
    pub limit: usize,
}

impl SourceRadio {
    pub fn new(net: Arc<NetworkManager>) -> Arc<Self> {
        let bases = match env::var("NAKAR_MUSIC_RADIO_URL") {
            Ok(u) if !u.trim().is_empty() => vec![u.trim().trim_end_matches('/').to_string()],
            _ => DEFAULT_MIRRORS.iter().map(|s| (*s).to_string()).collect(),
        };
        Arc::new(Self { net, bases })
    }

    fn request_json(
        &self,
        path_and_query: &str,
        ttl: Duration,
        cancel: Option<&AtomicBool>,
    ) -> Result<V> {
        let mut last_err = None;
        for base in &self.bases {
            let url = format!("{base}{path_and_query}");
            match self
                .net
                .get_text("radio-browser", &url, ttl, PAUSE_RADIO, 12, cancel)
            {
                Ok(txt) => {
                    return serde_json::from_str::<V>(&txt).map_err(|_| {
                        failure("format", t("Radio Browser returned an invalid response"))
                    });
                }
                Err(e) => {
                    last_err = Some(e);
                }
            }
        }
        Err(last_err.unwrap_or_else(|| failure("source", t("Could not reach Radio Browser"))))
    }

    /// Browses stations by text, country, language, and style (tag).
    pub fn explore(&self, f: &FilterRadio<'_>, cancel: Option<&AtomicBool>) -> Result<Vec<Track>> {
        let lim = f.limit.clamp(1, 100);
        let ord = match f.order {
            "votes" | "clickcount" | "name" | "bitrate" => f.order,
            _ => "clickcount",
        };
        let mut params = vec![
            format!("limit={lim}"),
            "hidebroken=true".to_string(),
            format!("order={ord}"),
            "reverse=true".to_string(),
        ];
        let q = f.q.trim();
        let country = f.country.trim();
        let language = f.language.trim();
        let tag = f.tag.trim();
        if !q.is_empty() {
            params.push(format!("name={}", enc(q)));
        }
        if !country.is_empty() {
            if country.len() == 2 && country.bytes().all(|b| b.is_ascii_alphabetic()) {
                params.push(format!("countrycode={}", enc(&country.to_uppercase())));
            } else {
                params.push(format!("country={}", enc(country)));
            }
        }
        if !language.is_empty() {
            params.push(format!("language={}", enc(&language.to_lowercase())));
        }
        if !tag.is_empty() {
            params.push(format!("tag={}", enc(&tag.to_lowercase())));
        }
        let path = format!("/json/stations/search?{}", params.join("&"));
        let v = self.request_json(&path, TTL_RADIO, cancel)?;
        Ok(parse_stations(&v))
    }

    /// Returns lists of the most popular countries, languages, and styles for filters.
    pub fn facets(&self, cancel: Option<&AtomicBool>) -> Result<FacetsRadio> {
        let countries = self
            .request_json(
                "/json/countries?order=stationcount&reverse=true&limit=30&hidebroken=true",
                TTL_FACETS,
                cancel,
            )
            .map(|v| parse_facets(&v, true))
            .unwrap_or_default();
        let languages = self
            .request_json(
                "/json/languages?order=stationcount&reverse=true&limit=25&hidebroken=true",
                TTL_FACETS,
                cancel,
            )
            .map(|v| parse_facets(&v, false))
            .unwrap_or_default();
        let tags = self
            .request_json(
                "/json/tags?order=stationcount&reverse=true&limit=30&hidebroken=true",
                TTL_FACETS,
                cancel,
            )
            .map(|v| parse_facets(&v, false))
            .unwrap_or_default();
        Ok(FacetsRadio {
            countries,
            languages,
            tags,
        })
    }
}

fn enc(s: &str) -> String {
    utf8_percent_encode(s, NON_ALPHANUMERIC).to_string()
}

/// Translates the Radio Browser country (ISO code or English name) to the user's language.
fn local_country_name(code: &str, name_in: &str) -> String {
    // untranslated: from here
    let iso = match code.to_ascii_uppercase().as_str() {
        c if c.len() == 2 => c.to_string(),
        _ => match name_in.to_ascii_lowercase().as_str() {
            "spain" => "ES",
            "mexico" => "MX",
            "colombia" => "CO",
            "argentina" => "AR",
            "chile" => "CL",
            "peru" => "PE",
            "united states" | "the united states of america" | "uses" => "US",
            "united kingdom" | "the united kingdom of great britain and northern ireland" => "GB",
            "germany" => "DE",
            "france" => "FR",
            "italy" => "IT",
            "portugal" => "PT",
            "brazil" => "BR",
            "canada" => "CA",
            "netherlands" | "the netherlands" => "NL",
            "belgium" => "BE",
            "switzerland" => "CH",
            "austria" => "AT",
            "poland" => "PL",
            "russia" | "the russian federation" => "RU",
            "sweden" => "SE",
            "greece" => "GR",
            "turkey" => "TR",
            "japan" => "JP",
            "australia" => "AU",
            "india" => "IN",
            "ukraine" => "UA",
            "romania" => "RO",
            "czechia" | "czech republic" => "CZ",
            "china" => "CN",
            "south korea" => "KR",
            "venezuela" => "VE",
            "ecuador" => "EC",
            "uruguay" => "UY",
            "paraguay" => "PY",
            "bolivia" => "BO",
            "costa rica" => "CR",
            "panama" => "PA",
            "dominican republic" => "DO",
            _ => "",
        }
        .to_string(),
    };
    // untranslated: to here
    let es = match iso.as_str() {
        "ES" => t("Spain"),
        "MX" => t("Mexico"),
        "CO" => t("Colombia"),
        "AR" => t("Argentina"),
        "CL" => t("Chile"),
        "PE" => t("Peru"),
        "US" => t("United States"),
        "GB" => t("United Kingdom"),
        "DE" => t("Germany"),
        "FR" => t("France"),
        "IT" => t("Italy"),
        "PT" => t("Portugal"),
        "BR" => t("Brazil"),
        "CA" => t("Canada"),
        "NL" => t("Netherlands"),
        "BE" => t("Belgium"),
        "CH" => t("Switzerland"),
        "AT" => t("Austria"),
        "PL" => t("Poland"),
        "RU" => t("Russia"),
        "SE" => t("Sweden"),
        "GR" => t("Greece"),
        "TR" => t("Turkey"),
        "JP" => t("Japan"),
        "AU" => t("Australia"),
        "IN" => t("India"),
        "UA" => t("Ukraine"),
        "RO" => t("Romania"),
        "CZ" => t("Czechia"),
        "CN" => t("China"),
        "KR" => t("South Korea"),
        "VE" => t("Venezuela"),
        "EC" => t("Ecuador"),
        "UY" => t("Uruguay"),
        "PY" => t("Paraguay"),
        "BO" => t("Bolivia"),
        "CR" => t("Costa Rica"),
        "PA" => t("Panama"),
        "DO" => t("Dominican Republic"),
        _ => return name_in.to_string(),
    };
    es.to_string()
}

fn parse_facets(v: &V, is_country: bool) -> Vec<FacetRadio> {
    v.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|e| {
                    let name = e["name"].as_str()?.trim();
                    if name.is_empty() {
                        return None;
                    }
                    let count = e["stationcount"].as_u64().unwrap_or(0);
                    let code = if is_country {
                        e["iso_3166_1"].as_str().unwrap_or("").to_string()
                    } else {
                        String::new()
                    };
                    Some(FacetRadio {
                        name: name.to_string(),
                        count,
                        code,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn parse_stations(v: &V) -> Vec<Track> {
    let Some(arr) = v.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|e| {
            let uuid = e["stationuuid"].as_str().unwrap_or("").trim();
            let name = e["name"].as_str().unwrap_or("").trim();
            let url = e["url_resolved"]
                .as_str()
                .filter(|s| !s.is_empty())
                .or_else(|| e["url"].as_str())
                .unwrap_or("")
                .trim();
            if name.is_empty() || url.is_empty() {
                return None;
            }
            let country_raw = e["country"].as_str().unwrap_or("").trim();
            let country_code = e["countrycode"].as_str().unwrap_or("").trim();
            let country = local_country_name(country_code, country_raw);
            let language = e["language"].as_str().unwrap_or("").trim().to_string();
            let tags = e["tags"].as_str().unwrap_or("").trim().to_string();
            let bitrate = e["bitrate"].as_u64().unwrap_or(0) as u32;
            let codec = e["codec"].as_str().unwrap_or("").trim();
            let mut sub_parts = Vec::new();
            if !country.is_empty() {
                sub_parts.push(country.clone());
            }
            if !tags.is_empty() {
                let first_tag = tags
                    .split(',')
                    .take(2)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ");
                if !first_tag.is_empty() {
                    sub_parts.push(first_tag);
                }
            }
            if bitrate > 0 {
                if !codec.is_empty() {
                    sub_parts.push(format!("{codec} {bitrate} kbps"));
                } else {
                    sub_parts.push(format!("{bitrate} kbps"));
                }
            }
            Some(Track {
                id: format!(
                    "radio:{}",
                    if uuid.is_empty() {
                        crate::model::md5_hex(url.as_bytes())
                    } else {
                        uuid.to_string()
                    }
                ),
                source: "radio".to_string(),
                kind: "radio".to_string(),
                title: name.to_string(),
                artist: sub_parts.join(" · "),
                album: country.clone(),
                dur: 0,
                cover: e["favicon"].as_str().unwrap_or("").trim().to_string(),
                uri: url.to_string(),
                genre: tags,
                live: true,
                country,
                language,
                bitrate,
                ..Default::default()
            })
        })
        .collect()
}

impl Source for SourceRadio {
    fn id(&self) -> &'static str {
        "radio"
    }

    fn name(&self) -> &'static str {
        t("Internet radio")
    }

    fn state(&self) -> SourceState {
        if self.net.is_offline() {
            return SourceState {
                id: self.id().to_string(),
                name: self.name().to_string(),
                ok: false,
                detail: t("No internet connection").to_string(),
                code: Some("offline".to_string()),
            };
        }
        SourceState {
            id: self.id().to_string(),
            name: self.name().to_string(),
            ok: true,
            detail: t("Radio Browser available").to_string(),
            code: None,
        }
    }

    fn search(
        &self,
        query: &str,
        limit: usize,
        cancel: Option<&AtomicBool>,
    ) -> Result<SearchBlock> {
        let radios = self.explore(
            &FilterRadio {
                q: query,
                order: "clickcount",
                limit: limit.min(20),
                ..Default::default()
            },
            cancel,
        )?;
        Ok(SearchBlock {
            source: "radio".to_string(),
            radios,
            ..Default::default()
        })
    }

    fn resolve_stream(
        &self,
        track: &Track,
        _force_refresh: bool,
        _cancel: Option<&AtomicBool>,
    ) -> Result<ResolvedStream> {
        if track.uri.is_empty() {
            return Err(failure("input", t("Station has no stream URL")));
        }
        Ok(ResolvedStream {
            uri: track.uri.clone(),
            headers: HashMap::new(),
            expires_at: None,
            dur_ms: None,
            live: true,
        })
    }
}
