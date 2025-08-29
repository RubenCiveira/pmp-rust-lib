use crate::connector::Connector;
use crate::types::*;

#[cfg(feature = "github")]
use crate::providers::github;

pub async fn list_tasks(conn: &Connector, project: &ProjectRef, filter: TaskFilter) -> anyhow::Result<Page<Task>> {
    match conn.backend {
        Backend::Github => {
            #[cfg(feature = "github")]
            { github::list_tasks(conn, project, filter).await }

            #[cfg(not(feature = "github"))]
            { Err(anyhow::anyhow!("provider Github no está compilado (feature 'github' desactivada)")) }
        }
        Backend::Gitlab    => Err(anyhow::anyhow!("provider GitLab no implementado aún")),
        Backend::Jira      => Err(anyhow::anyhow!("provider Jira no implementado aún")),
        Backend::Openshift => Err(anyhow::anyhow!("provider OpenShift no implementado aún")),
    }
}

pub async fn get_task(conn: &Connector, key: &TaskKey) -> anyhow::Result<Task> {
    match conn.backend {
        Backend::Github => {
            #[cfg(feature = "github")]
            { github::get_task(conn, key).await }

            #[cfg(not(feature = "github"))]
            { Err(anyhow::anyhow!("provider Github no está compilado (feature 'github' desactivada)")) }
        }
        _ => Err(anyhow::anyhow!("get_task: provider no implementado aún")),
    }
}

pub async fn create_task(conn: &Connector, project: &ProjectRef, new: NewTask) -> anyhow::Result<Task> {
    match conn.backend {
        Backend::Github => {
            #[cfg(feature = "github")]
            { github::create_task(conn, project, new).await }

            #[cfg(not(feature = "github"))]
            { Err(anyhow::anyhow!("provider Github no está compilado (feature 'github' desactivada)")) }
        }
        _ => Err(anyhow::anyhow!("create_task: provider no implementado aún")),
    }
}

pub async fn add_comment(conn: &Connector, key: &TaskKey, body: String) -> anyhow::Result<Comment> {
    match conn.backend {
        Backend::Github => {
            #[cfg(feature = "github")]
            { github::add_comment(conn, key, body).await }

            #[cfg(not(feature = "github"))]
            { Err(anyhow::anyhow!("provider Github no está compilado (feature 'github' desactivada)")) }
        }
        _ => Err(anyhow::anyhow!("add_comment: provider no implementado aún")),
    }
}

// El resto aún sin implementar:
pub async fn update_task(_: &Connector, _: &TaskKey, _: TaskPatch) -> anyhow::Result<Task> {
    Err(anyhow::anyhow!("update_task: no implementado aún"))
}

pub async fn list_comments(
    conn: &Connector,
    key: &TaskKey,
    page: u32,
    per_page: u32
) -> anyhow::Result<Page<Comment>> {
    match conn.backend {
        Backend::Github => {
            #[cfg(feature = "github")]
            { github::list_comments(conn, key, page, per_page).await }
            #[cfg(not(feature = "github"))]
            { Err(anyhow::anyhow!("provider Github no compilado")) }
        }
        _ => Err(anyhow::anyhow!("list_comments: no implementado aún")),
    }
}

pub async fn transition_task(
    conn: &Connector,
    key: &TaskKey,
    to: TaskState
) -> anyhow::Result<Task> {
    match conn.backend {
        Backend::Github => {
            #[cfg(feature = "github")]
            { github::close_or_reopen(conn, key, to).await }
            #[cfg(not(feature = "github"))]
            { Err(anyhow::anyhow!("provider Github no compilado")) }
        }
        _ => Err(anyhow::anyhow!("transition_task: no implementado aún")),
    }
}