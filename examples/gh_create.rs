use projecthub_tasks::types::*;
use projecthub_tasks::{Connector};
use projecthub_tasks::tasks::create_task;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Uso:
    //   export GITHUB_TOKEN=ghp_xxx
    //   cargo run --features github --example gh_create -- "owner/repo" "Título de la issue" "Descripción opcional" "label1,label2" "user1,user2"
    //
    // Arg0 = owner/repo
    // Arg1 = title
    // Arg2 = description (opcional)
    // Arg3 = labels separados por coma (opcional)
    // Arg4 = assignees separados por coma (opcional)

    let token = std::env::var("GITHUB_TOKEN")
        .expect("exporta GITHUB_TOKEN con un token personal válido");

    let repo = std::env::args().nth(1)
        .expect("uso: gh_create owner/repo \"titulo\" [descripcion] [labels] [assignees]");

    let title = std::env::args().nth(2)
        .expect("falta el título: gh_create owner/repo \"titulo\" [descripcion] [labels] [assignees]");

    let description = std::env::args().nth(3);
    let labels: Vec<String> = std::env::args().nth(4)
        .map(|s| s.split(',').filter(|x| !x.is_empty()).map(|x| x.trim().to_string()).collect())
        .unwrap_or_default();

    let assignees: Vec<String> = std::env::args().nth(5)
        .map(|s| s.split(',').filter(|x| !x.is_empty()).map(|x| x.trim().to_string()).collect())
        .unwrap_or_default();

    let conn = Connector {
        backend: Backend::Github,
        base_url: None, // Para GitHub Enterprise: Some("https://github.miempresa.com/api/v3".into())
        auth: Auth::PersonalToken(token),
        headers: vec![],
        timeout_ms: Some(15_000),
    };

    let new_issue = NewTask {
        title,
        description,
        labels,
        assignees,
    };

    let created = create_task(&conn, &ProjectRef { key: repo }, new_issue).await?;
    println!("✅ Issue creada: #{} – {}", created.key.id, created.title);
    if let Some(u) = created.url.as_ref() {
        println!("URL: {u}");
    }
    Ok(())
}
