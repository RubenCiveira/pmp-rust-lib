use projecthub_tasks::types::*;
use projecthub_tasks::{Connector};
use projecthub_tasks::tasks::{get_task, list_comments};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Uso:
    // export GITHUB_TOKEN=ghp_xxx
    // cargo run --features github --example gh_get -- "owner/repo" ISSUE_NUMBER
    let token = std::env::var("GITHUB_TOKEN").expect("exporta GITHUB_TOKEN");

    let repo = std::env::args().nth(1).expect("uso: gh_get owner/repo ISSUE_NUMBER");
    let issue_number = std::env::args().nth(2).expect("falta ISSUE_NUMBER")
        .parse::<u64>().expect("ISSUE_NUMBER debe ser un número");

    let conn = Connector {
        backend: Backend::Github,
        base_url: None,
        auth: Auth::PersonalToken(token),
        headers: vec![],
        timeout_ms: Some(15_000),
    };

    let key = TaskKey {
        backend: Backend::Github,
        project: ProjectRef { key: repo.clone() },
        id: issue_number.to_string(),
    };

    let issue = get_task(&conn, &key).await?;
    println!("#{} – {}", issue.key.id, issue.title);
    if let Some(desc) = &issue.description {
        println!("---\n{}\n---", desc);
    }
    if let Some(url) = &issue.url {
        println!("URL: {url}");
    }
    println!("Estado: {:?} | Asignados: {}", issue.state,
        issue.assignees.iter().map(|u| u.username.clone()).collect::<Vec<_>>().join(", "));

    // Comentarios (traemos hasta 3 páginas x 100 = 300 comentarios)
    
    let mut page = 1;
    let per_page = 100;
    loop {
        let res = list_comments(&conn, &key, page, per_page).await?;
        if res.items.is_empty() && page == 1 {
            println!("\n— Sin comentarios —");
            break;
        }
        if page == 1 { println!("\nComentarios:"); }
        for c in &res.items {
            println!("- [{}] {}: {}", c.created_at, c.author.username, c.body.replace('\n', " "));
        }
        if !res.has_next || res.items.is_empty() || page >= 3 { break; }
        page += 1;
    }

    Ok(())
}
