use projecthub_tasks::types::*;
use projecthub_tasks::{Connector};
use projecthub_tasks::tasks::add_comment;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Uso:
    //   export GITHUB_TOKEN=ghp_xxx
    //   cargo run --features github --example gh_comment -- "owner/repo" ISSUE_NUMBER "texto del comentario"

    let token = std::env::var("GITHUB_TOKEN")
        .expect("exporta GITHUB_TOKEN con un token personal válido");

    let repo = std::env::args().nth(1)
        .expect("uso: gh_comment owner/repo ISSUE_NUMBER \"comentario\"");

    let issue_number = std::env::args().nth(2)
        .expect("falta ISSUE_NUMBER")
        .parse::<u64>()
        .expect("ISSUE_NUMBER debe ser un número");

    let body = std::env::args().nth(3)
        .expect("falta el texto del comentario");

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

    let comment = add_comment(&conn, &key, body).await?;
    println!("💬 Comentario añadido con id {}: {}", comment.id, comment.body);

    Ok(())
}
