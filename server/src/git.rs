use anyhow::{Context, Result};
use shared::{CommitNode, GitRef, RefType};
use std::process::Command;

fn run_git(repo_path: &str, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(repo_path)
        .args(args)
        .output()
        .context("failed to spawn git")?;

    if !output.status.success() {
        anyhow::bail!(
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(output.stdout)
}

pub fn is_git_repo(path: &str) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(path)
        .arg("rev-parse")
        .arg("--absolute-git-dir")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn fetch_commits(repo_path: &str) -> Result<Vec<CommitNode>> {
    let raw = run_git(
        repo_path,
        &[
            "log",
            "--all",
            "--topo-order",
            "--date=unix",
            "--pretty=format:%H%x00%P%x00%s%x00%an%x00%at",
        ],
    )?;
    parse_git_log(&raw)
}

pub fn fetch_refs(repo_path: &str) -> Result<Vec<GitRef>> {
    let raw = run_git(
        repo_path,
        &[
            "for-each-ref",
            // Note: for-each-ref expands %00 to NUL, but not %x00 (unlike
            // git log --pretty=format, where %x00 works and %00 does not).
            "--format=%(refname)%00%(objectname)%00%(refname:short)",
        ],
    )?;
    parse_git_refs(&raw)
}

fn classify_ref(refname: &str) -> RefType {
    if refname.starts_with("refs/heads/") {
        RefType::Branch
    } else if refname.starts_with("refs/tags/") {
        RefType::Tag
    } else {
        RefType::Other
    }
}

fn parse_git_log(data: &[u8]) -> Result<Vec<CommitNode>> {
    let text = String::from_utf8_lossy(data);
    let mut commits = Vec::new();

    for line in text.lines() {
        let fields: Vec<&str> = line.split('\0').collect();
        if fields.len() < 5 {
            continue;
        }

        let hash = fields[0].to_string();
        let parents: Vec<String> = fields[1]
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();
        let subject = fields[2].to_string();
        let author = fields[3].to_string();
        let timestamp: i64 = fields[4].parse().unwrap_or(0);

        commits.push(CommitNode {
            hash,
            parents,
            subject,
            author,
            timestamp,
            lane: 0,
            x: 0.0,
            y: 0.0,
        });
    }

    Ok(commits)
}

fn parse_git_refs(data: &[u8]) -> Result<Vec<GitRef>> {
    let text = String::from_utf8_lossy(data);
    let mut refs = Vec::new();

    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\0').collect();
        if fields.len() < 3 {
            continue;
        }

        let name = fields[0].to_string();
        let target = fields[1].to_string();
        let short_name = fields[2].to_string();
        let ref_type = classify_ref(&name);
        if ref_type == RefType::Other {
            continue;
        }

        refs.push(GitRef {
            name,
            ref_type,
            short_name,
            target,
        });
    }

    Ok(refs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_log_line() {
        let data = b"abc123\0def456 ghi789\0subject\0author\01700000000\n";
        let commits = parse_git_log(data).unwrap();
        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].hash, "abc123");
        assert_eq!(commits[0].parents, vec!["def456", "ghi789"]);
        assert_eq!(commits[0].subject, "subject");
        assert_eq!(commits[0].author, "author");
        assert_eq!(commits[0].timestamp, 1700000000);
    }

    #[test]
    fn parses_refs() {
        let data = b"refs/heads/main\0abc123\0main\nrefs/tags/v1.0\0def456\0v1.0\nrefs/remotes/origin/main\0abc\0origin/main\n";
        let refs = parse_git_refs(data).unwrap();
        assert_eq!(refs.len(), 2);
        assert_eq!(refs[0].ref_type, RefType::Branch);
        assert_eq!(refs[1].ref_type, RefType::Tag);
    }
}
