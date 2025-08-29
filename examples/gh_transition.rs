use projecthub_tasks::types::*;
use projecthub_tasks::{Connector};
use projecthub_tasks::tasks::transition_task;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Uso:
    // export GITHUB_TOKEN=ghp_xxx
    // cargo run --features github --example gh_transition -- "owner/repo" ISSUE_NUMBER close|open
    let token = std::env::var("GITHUB_TOKEN").expect("exporta GITHUB_TOKEN");

    let repo = std::env::args().nth(1).expect("uso: gh_transition owner/repo ISSUE_NUMBER close|open");
    let issue_number = std::env::args().nth(2).expect("falta ISSUE_NUMBER")
        .parse::<u64>().expect("ISSUE_NUMBER debe ser un número");
    let action = std::env::args().nth(3).expect("falta acción close|open");

    let to = match action.as_str() {
        "close" => TaskState::Closed,
        "open"  => TaskState::Open,
        _ => anyhow::bail!("acción desconocida: usa close|open"),
    };

    let conn = Connector {
        backend: Backend::Github,
        base_url: None,
        auth: Auth::PersonalToken(token),
        headers: vec![],
        timeout_ms: Some(15_000),
    };

    let key = TaskKey {
        backend: Backend::Github,
        project: ProjectRef { key: repo },
        id: issue_number.to_string(),
    };

    let updated = transition_task(&conn, &key, to).await?;
    println!("✅ Issue #{} ahora está en estado {:?}", updated.key.id, updated.state);
    if let Some(url) = &updated.url {
        println!("URL: {url}");
    }
    Ok(())
}
