//! Demo workspace data: stands in for `FsPort` until Phase 2 reads the
//! real project from the container's rootfs.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct FileNode {
    pub id: String,
    pub label: String,
    pub is_dir: bool,
    pub children: Vec<FileNode>,
}

impl FileNode {
    pub fn file(id: &str, label: &str) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            is_dir: false,
            children: vec![],
        }
    }

    pub fn dir(id: &str, label: &str, children: Vec<FileNode>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            is_dir: true,
            children,
        }
    }
}

pub struct Document {
    pub language: &'static str,
    pub content: &'static str,
}

pub fn project_tree() -> Vec<FileNode> {
    vec![
        FileNode::dir(
            "crates",
            "crates",
            vec![
                FileNode::dir(
                    "crates/qrush-core",
                    "qrush-core",
                    vec![FileNode::file("crates/qrush-core/src/lib.rs", "lib.rs")],
                ),
                FileNode::dir(
                    "crates/qrush-app",
                    "qrush-app",
                    vec![FileNode::file("crates/qrush-app/src/main.rs", "main.rs")],
                ),
            ],
        ),
        FileNode::file("Cargo.toml", "Cargo.toml"),
        FileNode::file("README.md", "README.md"),
    ]
}

pub fn documents() -> BTreeMap<&'static str, Document> {
    BTreeMap::from([
        (
            "crates/qrush-core/src/lib.rs",
            Document {
                language: "rust",
                content: "//! QRUSH IDE domain layer.\n//!\n//! Pure Rust: no NSH, no Android, no IO.\n\npub mod error;\npub mod events;\npub mod path_mapper;\npub mod ports;\n",
            },
        ),
        (
            "crates/qrush-app/src/main.rs",
            Document {
                language: "rust",
                content: "use qrush_app::shell;\n\nfn main() {\n    // The NSH runner mounts App; this is for illustration.\n    shell::run();\n}\n",
            },
        ),
        (
            "Cargo.toml",
            Document {
                language: "toml",
                content: "[workspace]\nresolver = \"2\"\nmembers = [\n    \"crates/qrush-core\",\n    \"crates/qrush-infra\",\n    \"crates/qrush-app\",\n]\n",
            },
        ),
        (
            "README.md",
            Document {
                language: "markdown",
                content: "# QRUSH IDE\n\nRust-first IDE that runs on an Android tablet.\n\n- Domain: `qrush-core` (pure Rust, ports + events)\n- Adapters: `qrush-infra`\n- App: `qrush-app` (NSH UI)\n",
            },
        ),
    ])
}

/// Language for a file the demo has no document for.
pub fn language_for(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("rs") => "rust",
        Some("toml") => "toml",
        Some("md") => "markdown",
        Some("json") => "json",
        _ => "text",
    }
}
