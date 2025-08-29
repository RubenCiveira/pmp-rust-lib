use projecthub_tasks::types::*;
use projecthub_tasks::{Connector};
use projecthub_tasks::tasks::list_tasks;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let token = std::env::var("GITHUB_TOKEN")
        .expect("exporta GITHUB_TOKEN con un token personal");
    let project = std::env::args().nth(1)
        .expect("uso: cargo run --example gh_list --features github -- owner/repo");

    let conn = Connector {
        backend: Backend::Github,
        base_url: None,
        auth: Auth::PersonalToken(token),
        headers: vec![],
        timeout_ms: Some(15_000),
    };

    let page = list_tasks(&conn, &ProjectRef { key: project }, TaskFilter::default()).await?;
    println!("{} issues:", page.items.len());
    for t in page.items.iter().take(5) {
        println!("- #{} {}", t.key.id, t.title);
    }
    Ok(())
}
