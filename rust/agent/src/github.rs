//! The user's PRs, using their `gh` and session. Read-only.
use anyhow::{Context, Result, bail, ensure};
use nakar_language::t;
use serde_json::{Value as V, json};
use std::process::{Command, Stdio};

const QUERY: &str = "query{viewer{login} \
revisar:search(query:\"is:pr is:open archived:false draft:false review-requested:@me\",type:ISSUE,first:20){nodes{... on PullRequest{\
number title url author{login} repository{nameWithOwner}}}} \
mias:search(query:\"is:pr is:open archived:false author:@me\",type:ISSUE,first:20){nodes{... on PullRequest{\
number title url repository{nameWithOwner} reviewDecision mergeable headRefOid commits(last:1){nodes{commit{statusCheckRollup{state}}}}}}}}";

fn gh(args: &[&str]) -> Result<Vec<u8>> {
    let o = Command::new("gh")
        .args(args)
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_NO_UPDATE_NOTIFIER", "1")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .context(t(
            "The GitHub program is missing. It comes with “For creators”",
        ))?;
    ensure!(
        o.status.success(),
        t("GitHub didn't answer. Check that you're signed in")
    );
    Ok(o.stdout)
}

pub fn state() -> V {
    let has = super::has("gh");
    json!({"has": has, "session": has && gh(&["auth", "status", "--active"]).is_ok()})
}

pub fn news() -> Result<V> {
    let r: V = serde_json::from_slice(&gh(&["api", "graphql", "-f", &format!("query={QUERY}")])?)?;
    ensure!(
        r["data"]["mine"].is_object(),
        t("GitHub didn't answer. Check that you're signed in")
    );
    Ok(sorts(&r["data"]))
}

/// From what GitHub reports to what deserves a notification. `id` changes when there is something new to report about that PR.
fn sorts(d: &V) -> V {
    let nodes = |x: &V| x["nodes"].as_array().cloned().unwrap_or_default();
    let mut notices = Vec::new();
    let mut di = |p: &V, kind: &str, mark: &str| {
        let Some(url) = p["url"].as_str().filter(|u| es_pr(u)) else {
            return;
        };
        let repo = p["repository"]["nameWithOwner"].as_str().unwrap_or("");
        notices.push(json!({
            "id": format!("{kind}:{url}:{mark}"), "kind": kind, "url": url, "number": p["number"],
            "title": p["title"], "repo": repo.rsplit('/').next().unwrap_or(repo), "author": p["author"]["login"],
        }));
    };
    for p in nodes(&d["review"]) {
        di(&p, "review", "");
    }
    let mine = nodes(&d["mine"]);
    for p in &mine {
        let tip = p["headRefOid"].as_str().unwrap_or("");
        if p["mergeable"] == "CONFLICTING" {
            di(p, "conflict", tip);
        }
        let tests = &p["commits"]["nodes"][0]["commit"]["statusCheckRollup"]["state"];
        if tests == "FAILURE" || tests == "ERROR" {
            di(p, "fails", tip);
        }
        match p["reviewDecision"].as_str() {
            Some("APPROVED") => di(p, "approved", ""),
            Some("CHANGES_REQUESTED") => di(p, "changes", tip),
            _ => {}
        }
    }
    json!({"notices": notices, "mine": mine.iter().map(|p| json!({"url": p["url"], "title": p["title"], "number": p["number"]})).collect::<Vec<_>>()})
}

/// `https://github.com/who/what/pull/12`, and nothing else: what is passed to `gh` can never be a flag or anything else.
fn es_pr(url: &str) -> bool {
    let Some(r) = url.strip_prefix("https://github.com/") else {
        return false;
    };
    let p: Vec<_> = r.split('/').collect();
    let good = |s: &str| {
        !s.is_empty()
            && !s.starts_with('-')
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    p.len() == 4
        && good(p[0])
        && good(p[1])
        && p[2] == "pull"
        && !p[3].is_empty()
        && p[3].bytes().all(|b| b.is_ascii_digit())
}

pub struct Pr {
    pub repo: String,
    pub number: String,
    pub title: String,
    pub text: String,
}
pub fn read(url: &str) -> Result<Pr> {
    if !es_pr(url) {
        bail!(t("That isn't the address of a GitHub PR"));
    }
    let f: V = serde_json::from_slice(&gh(&["pr", "view", url, "--json", "title,body"])?)?;
    let changes = String::from_utf8_lossy(&gh(&["pr", "diff", url])?).to_string();
    let p: Vec<_> = url.split('/').collect();
    let title = f["title"].as_str().unwrap_or("").to_string();
    Ok(Pr {
        repo: p[4].into(),
        number: p[6].into(),
        text: format!(
            "# {title}\n\n{}\n\n```diff\n{changes}\n```",
            f["body"].as_str().unwrap_or("")
        ),
        title,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pr_addresses() {
        assert!(es_pr("https://github.com/a/b.c/pull/12"));
        for bad in [
            "",
            "--web",
            "https://github.com/a/b/pull/12/files",
            "https://github.com/a/b/issues/1",
            "https://github.com/-a/b/pull/1",
            "http://github.com/a/b/pull/1",
            "https://github.com.x.com/a/b/pull/1",
            "https://github.com/a/b/pull/1;ls",
        ] {
            assert!(!es_pr(bad), "{bad}");
        }
    }

    #[test]
    fn what_deserves_a_notice() {
        let pr = |n: u32, more: V| {
            let mut p = json!({"number": n, "title": "T", "url": format!("https://github.com/a/b/pull/{n}"),
                "repository": {"nameWithOwner": "a/b"}, "headRefOid": "abc", "mergeable": "MERGEABLE"});
            for (k, v) in more.as_object().unwrap() {
                p[k] = v.clone();
            }
            p
        };
        let fails = json!({"nodes": [{"commit": {"statusCheckRollup": {"state": "FAILURE"}}}]});
        let v = sorts(&json!({
            "review": {"nodes": [pr(1, json!({"author": {"login": "eva"}}))]},
            "mine": {"nodes": [pr(2, json!({})), pr(3, json!({"commits": fails})), pr(4, json!({"reviewDecision": "APPROVED"})),
                pr(5, json!({"mergeable": "CONFLICTING"}))]},
        }));
        let kinds: Vec<_> = v["notices"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["kind"].as_str().unwrap())
            .collect();
        assert_eq!(kinds, ["review", "fails", "approved", "conflict"]);
        assert_eq!(
            v["notices"][1]["id"],
            "fails:https://github.com/a/b/pull/3:abc"
        );
        assert_eq!(v["notices"][0]["author"], "eva");
        assert_eq!(v["mine"].as_array().unwrap().len(), 4);
    }
}
