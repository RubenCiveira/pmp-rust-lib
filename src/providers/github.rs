use crate::{Connector};
use crate::types::*;
use anyhow::{Context, anyhow};

use octocrab::Octocrab;
use octocrab::params::State;
use url::Url;
use octocrab::models::IssueState as GhIssueState;

pub async fn list_tasks(conn: &Connector, project: &ProjectRef, filter: TaskFilter) -> anyhow::Result<Page<Task>> {
    let (owner, repo) = split_owner_repo(&project.key)?;

    let octo = build_octocrab(conn)?;
    // let mut q = octo.issues(owner, repo).list();
    let issues = octo.issues(owner, repo);
    let mut q = issues.list();

    // Estado: State::{Open, Closed, All}
    if let Some(states) = &filter.state {
        let has_closed = states.iter().any(|s| matches!(s, TaskState::Closed | TaskState::Done));
        let has_open   = states.iter().any(|s| matches!(s, TaskState::Open | TaskState::InProgress | TaskState::Backlog));
        let st = if has_closed && has_open { State::All } else if has_closed { State::Closed } else { State::Open };
        q = q.state(st);
    } else {
        q = q.state(State::All);
    }

    if let Some(per) = filter.per_page {
        let per = per.min(100) as u8; // GitHub máx 100
        q = q.per_page(per);
    }
    if let Some(p) = filter.page {
        q = q.page(p);
    }

    let res = q.send().await?;
    let items = res.items.into_iter().map(map_issue).collect();

    Ok(Page {
        items,
        page: filter.page.unwrap_or(1),
        per_page: filter.per_page.unwrap_or(30),
        total: None,
        has_next: res.next.is_some(),
    })
}

pub async fn get_task(conn: &Connector, key: &TaskKey) -> anyhow::Result<Task> {
    let (owner, repo) = split_owner_repo(&key.project.key)?;
    let num: u64 = key.id.parse().context("id de issue no numérico")?;
    let octo = build_octocrab(conn)?;
    let gh = octo.issues(owner, repo).get(num).await?;
    Ok(map_issue(gh))
}

pub async fn create_task(conn: &Connector, project: &ProjectRef, new_task: NewTask) -> anyhow::Result<Task> {
    let (owner, repo) = split_owner_repo(&project.key)?;
    let octo = build_octocrab(conn)?;
    let issues = octo.issues(owner, repo);

    let mut b = issues.create(new_task.title.clone());
    if let Some(desc) = new_task.description.clone() { b = b.body(desc); }
    if !new_task.labels.is_empty() { b = b.labels(new_task.labels.clone()); }
    if !new_task.assignees.is_empty() { b = b.assignees(new_task.assignees.clone()); }

    let gh = b.send().await?;
    Ok(map_issue(gh))
}

pub async fn add_comment(conn: &Connector, key: &TaskKey, body: String) -> anyhow::Result<Comment> {
    let (owner, repo) = split_owner_repo(&key.project.key)?;
    let num: u64 = key.id.parse().context("id de issue no numérico")?;
    let octo = build_octocrab(conn)?;
    let c = octo.issues(owner, repo).create_comment(num, body).await?;
    Ok(Comment {
        id: c.id.to_string(),
        author: UserRef {
            id: c.user.id.0.to_string(),
            username: c.user.login.clone(),
            display_name: c.user.login,
            avatar_url: Some(c.user.avatar_url.to_string()),
        },
        body: c.body.unwrap_or_default(),
        created_at: c.created_at.to_rfc3339(),
        updated_at: None,
    })
}

fn build_octocrab(conn: &Connector) -> anyhow::Result<Octocrab> {
    let mut b = Octocrab::builder();

    if let Some(base) = &conn.base_url {
        b = b.base_uri(base).map_err(|e| anyhow!(e))?;
    }
    match &conn.auth {
        Auth::PersonalToken(t) => { b = b.personal_token(t.clone()); }
        Auth::OAuth { access_token, .. } => { b = b.personal_token(access_token.clone()); } // simplificado
        Auth::Basic { .. } | Auth::None => {}
    }
    Ok(b.build()?)
}

fn split_owner_repo(s: &str) -> anyhow::Result<(&str, &str)> {
    let mut it = s.split('/');
    let owner = it.next().context("faltan owner/repo")?;
    let repo  = it.next().context("faltan owner/repo")?;
    Ok((owner, repo))
}

fn owner_repo_from_api_url(url: &Url) -> Option<(String, String)> {
    // Ej.: https://api.github.com/repos/{owner}/{repo}
    let mut segs = url.path_segments()?;
    let _repos = segs.next()?; // "repos"
    let owner = segs.next()?.to_string();
    let repo  = segs.next()?.to_string();
    Some((owner, repo))
}

fn map_issue(i: octocrab::models::issues::Issue) -> Task {
    let (owner, repo) = owner_repo_from_api_url(&i.repository_url)
        .unwrap_or_else(|| ("".into(), "".into()));

    Task {
        key: TaskKey {
            backend: Backend::Github,
            project: ProjectRef { key: format!("{}/{}", owner, repo) },
            id: i.number.to_string(),
        },
        title: i.title,
        description: i.body,
        state: match i.state {
            GhIssueState::Open   => TaskState::Open,
            GhIssueState::Closed => TaskState::Closed,
            _ => TaskState::Open, // fallback razonable (o TaskState::Backlog si te encaja mejor)
        },
        assignees: i.assignees.into_iter().map(|u| UserRef {
            id: u.id.0.to_string(),
            username: u.login.clone(),
            display_name: u.login,
            avatar_url: Some(u.avatar_url.to_string()),
        }).collect(),
        labels: vec![], // TODO: mapear labels si las necesitas
        created_at: i.created_at.to_rfc3339(),
        updated_at: Some(i.updated_at.to_rfc3339()),
        url: Some(i.html_url.to_string()),
    }
}

pub async fn list_comments(
    conn: &Connector,
    key: &TaskKey,
    page: u32,
    per_page: u32,
) -> anyhow::Result<Page<Comment>> {
    let (owner, repo) = split_owner_repo(&key.project.key)?;
    let num: u64 = key.id.parse().context("id de issue no numérico")?;
    let octo = build_octocrab(conn)?;
    let issues = octo.issues(owner, repo);

    let mut q = issues.list_comments(num);
    q = q.per_page(per_page.min(100) as u8).page(page);

    let res = q.send().await?;
    let items = res.items.into_iter().map(|c| Comment {
        id: c.id.to_string(),
        author: UserRef {
            id: c.user.id.0.to_string(),
            username: c.user.login.clone(),
            display_name: c.user.login,
            avatar_url: Some(c.user.avatar_url.to_string()),
        },
        body: c.body.unwrap_or_default(),
        created_at: c.created_at.to_rfc3339(),
        updated_at: c.updated_at.map(|d| d.to_rfc3339()),
    }).collect();

    Ok(Page { items, page, per_page, total: None, has_next: res.next.is_some() })
}

pub async fn close_or_reopen(
    conn: &Connector,
    key: &TaskKey,
    to: TaskState,
) -> anyhow::Result<Task> {
    use octocrab::models::IssueState as GhIssueState; // <-- usa models aquí

    let (owner, repo) = split_owner_repo(&key.project.key)?;
    let num: u64 = key.id.parse().context("id de issue no numérico")?;
    let octo = build_octocrab(conn)?;
    let issues = octo.issues(owner, repo);

    let new_state = match to {
        TaskState::Closed | TaskState::Done => GhIssueState::Closed,
        _ => GhIssueState::Open,
    };

    let gh = issues.update(num).state(new_state).send().await?;
    Ok(map_issue(gh))
}
