
# ProjectHub Tasks

ProjectHub Tasks es una librería en Rust que ofrece una API unificada para gestionar tareas/issues en distintos backends de gestión de proyectos (GitHub, GitLab, Jira, OpenShift…).

Actualmente soporta:

✅ GitHub (listar issues, crear, añadir comentarios, cerrar/reabrir)

🔜 GitLab, Jira, OpenShift (en roadmap)

La librería expone tipos de dominio comunes (Task, Comment, TaskState, etc.) y funciones de alto nivel que reciben siempre un Connector, el cual define el backend y la autenticación a utilizar.

## 🚀 Instalación

En tu Cargo.toml:

```toml
[dependencies]
projecthub-tasks = { git = "https://github.com/tuusuario/projecthub-tasks.git", features = ["github"] }
```

## 📦 Estructura principal

types.rs → DTOs unificados (Task, Comment, Page<T>, etc.)

connector.rs → definición de Connector (backend, auth, base_url, headers…)

tasks.rs → funciones de alto nivel (list_tasks, create_task, add_comment, transition_task, etc.)

providers/github.rs → implementación para GitHub

## 🔑 Autenticación

El Connector soporta varios modos:

Auth::PersonalToken("...") → típico en GitHub/GitLab

Auth::Basic { username, password }

Auth::OAuth { access_token, refresh_token }

Auth::None

Ejemplo para GitHub:

```rust
use projecthub_tasks::{Connector};
use projecthub_tasks::types::{Backend, Auth};

let conn = Connector {
backend: Backend::Github,
base_url: None, // para GitHub Enterprise usar Some("https://github.miempresa.com/api/v3")
auth: Auth::PersonalToken(std::env::var("GITHUB_TOKEN").unwrap()),
headers: vec![],
timeout_ms: Some(15_000),
};
```

## 🧑‍💻 Ejemplos incluidos

Todos los ejemplos requieren exportar un GITHUB_TOKEN válido:

```bash
export GITHUB_TOKEN=ghp_xxxxxxxxxxxxxxxxxxxxx
```

### Listar issues

```bash
cargo run --features github --example gh_list -- "owner/repo"
```

### Crear una issue
```bash
cargo run --features github --example gh_create -- "owner/repo" "Título" "Descripción opcional" "bug,help wanted" "usuarioAsignado"
```

### Consultar issue + comentarios

```bash
cargo run --features github --example gh_get -- "owner/repo" 1
```

### Añadir un comentario

```bash
cargo run --features github --example gh_comment -- "owner/repo" 1 "Texto del comentario"
```

### Cerrar o reabrir una issue

```bash
cargo run --features github --example gh_transition -- "owner/repo" 1 close
cargo run --features github --example gh_transition -- "owner/repo" 1 open
```

## 📋 Roadmap

 Soporte para GitLab (via gitlab crate )

 Soporte para Jira (REST API)

 Tests de integración automáticos

 Publicar en crates.io

## 📝 Licencia

Apache 2.0 — ver LICENSE

## 🤝 Contribuir
¡PRs bienvenidos! La idea es crecer hacia un SDK multi-backend sencillo de usar en aplicaciones Rust (CLI tools, backends, integraciones).