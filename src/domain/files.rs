//! The project tree shown in the explorer, and the open documents.

use std::collections::BTreeMap;

/// One entry of the project tree.
#[derive(Clone, Debug, PartialEq)]
pub struct FileNode {
    /// Stable id, also the path relative to the project root.
    pub id: String,
    pub label: String,
    pub is_dir: bool,
    pub children: Vec<FileNode>,
}

impl FileNode {
    pub fn file(id: &str, label: &str) -> Self {
        Self { id: id.into(), label: label.into(), is_dir: false, children: vec![] }
    }

    pub fn dir(id: &str, label: &str, children: Vec<FileNode>) -> Self {
        Self { id: id.into(), label: label.into(), is_dir: true, children }
    }
}

/// A document open in the editor area.
#[derive(Clone, Debug)]
pub struct Document {
    /// Same id as the file tree node.
    pub id: String,
    pub language: String,
    pub content: String,
}

/// The demo project this IDE opens with.
pub fn demo_project() -> Vec<FileNode> {
    vec![
        FileNode::dir(
            "src",
            "src",
            vec![
                FileNode::file("src/main.rs", "main.rs"),
                FileNode::file("src/ide.rs", "ide.rs"),
                FileNode::dir(
                    "src/ui",
                    "ui",
                    vec![
                        FileNode::file("src/ui/button.rs", "button.rs"),
                        FileNode::file("src/ui/panel.rs", "panel.rs"),
                    ],
                ),
            ],
        ),
        FileNode::file("Cargo.toml", "Cargo.toml"),
        FileNode::file("README.md", "README.md"),
    ]
}

/// The documents the demo project ships with, keyed by file id.
pub fn demo_documents() -> BTreeMap<String, Document> {
    let mut docs = BTreeMap::new();
    let main = "fn main() {\n    let ide = Ide::new();\n    ide.run();\n}\n";
    docs.insert(
        "src/main.rs".to_string(),
        Document { id: "src/main.rs".into(), language: "rust".into(), content: main.into() },
    );
    let ide = "//! The IDE shell: explorer, editor, terminal.\n\npub struct Ide;\n\nimpl Ide {\n    pub fn new() -> Self { Self }\n\n    pub fn run(&self) {\n        println!(\"ready\");\n    }\n}\n";
    docs.insert(
        "src/ide.rs".to_string(),
        Document { id: "src/ide.rs".into(), language: "rust".into(), content: ide.into() },
    );
    docs
}
