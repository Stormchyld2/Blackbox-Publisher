use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::{Path, PathBuf, Component}, collections::HashSet};

#[derive(Deserialize, Serialize)]
#[serde(rename_all="camelCase")]
struct Book { schema_version: u32, id: String, title: String, css: String, sections: Vec<Section> }
#[derive(Deserialize, Serialize)]
struct Section { path: String, r#type: String }
#[derive(Serialize)]
pub struct Loaded { book: Book, drafts: Vec<String>, stylesheet: String, root: String }

fn resolve(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let path = Path::new(relative);
    if relative.is_empty() || path.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(format!("Invalid relative path: {relative}"));
    }
    let full = root.join(path).canonicalize().map_err(|e| e.to_string())?;
    if !full.starts_with(root) || !full.is_file() { return Err(format!("Invalid source: {relative}")); }
    Ok(full)
}
fn read_book(root: &Path) -> Result<Book, String> {
    let manifest = resolve(root, "book.json")?;
    let book: Book = serde_json::from_str(&fs::read_to_string(manifest).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    if book.schema_version != 1 || book.id.trim().is_empty() || book.title.trim().is_empty() || book.sections.is_empty() {
        return Err("Invalid book manifest".into());
    }
    let mut seen = HashSet::new();
    for section in &book.sections {
        let path = resolve(root, &section.path)?;
        if path.extension().and_then(|s| s.to_str()) != Some("md") || !seen.insert(path) {
            return Err(format!("Duplicate or non-Markdown section: {}", section.path));
        }
    }
    if resolve(root, &book.css)?.extension().and_then(|s| s.to_str()) != Some("css") {
        return Err("Expected a CSS stylesheet".into());
    }
    Ok(book)
}
fn load(root: &Path) -> Result<Loaded, String> {
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let book = read_book(&root)?;
    let drafts = book.sections.iter().map(|s| fs::read_to_string(resolve(&root, &s.path)?).map_err(|e| e.to_string())).collect::<Result<Vec<_>,_>>()?;
    let stylesheet = fs::read_to_string(resolve(&root, &book.css)?).map_err(|e| e.to_string())?;
    Ok(Loaded { book, drafts, stylesheet, root: root.to_str().ok_or("Non-UTF8 root")?.into() })
}
#[tauri::command]
pub async fn open_book() -> Result<Option<Loaded>, String> {
    let selected = rfd::AsyncFileDialog::new().set_title("Open book folder containing book.json").pick_folder().await;
    selected.map(|folder| load(folder.path())).transpose()
}
#[tauri::command]
pub fn save_source(root: String, path: String, expected: String, content: String) -> Result<(), String> {
    let root = Path::new(&root).canonicalize().map_err(|e| e.to_string())?;
    let book = read_book(&root)?;
    if path != book.css && !book.sections.iter().any(|s| s.path == path) { return Err("File is not in the manifest".into()); }
    let file = resolve(&root, &path)?;
    if fs::read_to_string(&file).map_err(|e| e.to_string())? != expected { return Err("File changed on disk; reopen the book before saving.".into()); }
    let mut temp = tempfile::NamedTempFile::new_in(file.parent().ok_or("Missing parent")?).map_err(|e| e.to_string())?;
    temp.write_all(content.as_bytes()).map_err(|e| e.to_string())?;
    temp.as_file().sync_all().map_err(|e| e.to_string())?;
    if fs::read_to_string(&file).map_err(|e| e.to_string())? != expected { return Err("File changed during save.".into()); }
    temp.persist(&file).map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Deserialize)]
struct Template { directories: Vec<String>, sections: Vec<Starter> }
#[derive(Deserialize)]
struct Starter { path: String, r#type: String, content: String }

fn create_package(parent: &Path, title: &str, author: &str, template: &str, page_size: &str) -> Result<Loaded, String> {
    let title = title.trim();
    if title.is_empty() || title.len() > 160 || title.chars().any(char::is_control) || author.chars().any(char::is_control) { return Err("Invalid title or author".into()); }
    let id = title.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>();
    let id = id.split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-");
    if id.is_empty() || id.len() > 100 { return Err("Title must produce a folder name of 1–100 ASCII characters".into()); }
    let stylesheet = match template {
        "blank" => include_str!("../../templates/blank.css"),
        "blackbox" => include_str!("../../templates/blackbox.css"),
        _ => return Err("Unknown template".into()),
    };
    let size = match page_size { "letter" => "letter", "a4" => "A4", _ => return Err("Unknown page size".into()) };
    let spec: Template = serde_json::from_str(include_str!("../../templates/structure.json")).map_err(|e| e.to_string())?;
    let parent = parent.canonicalize().map_err(|e| e.to_string())?;
    let root = parent.join(&id);
    fs::create_dir(&root).map_err(|e| format!("Cannot create new book folder (existing folders are never overwritten): {e}"))?;
    let result = (|| -> Result<Loaded, String> {
        for dir in &spec.directories { fs::create_dir_all(root.join(dir)).map_err(|e| e.to_string())?; }
        for section in &spec.sections {
            let content = section.content.replace("{{title}}", title).replace("{{author}}", author);
            fs::OpenOptions::new().write(true).create_new(true).open(root.join(&section.path)).and_then(|mut f| f.write_all(content.as_bytes())).map_err(|e| e.to_string())?;
        }
        let manifest = serde_json::json!({"schemaVersion":1,"id":id,"title":title,"author":author,"theme":template,"pageSize":page_size,"css":"book.css","sections":spec.sections.iter().map(|s| serde_json::json!({"path":s.path,"type":s.r#type})).collect::<Vec<_>>()});
        fs::OpenOptions::new().write(true).create_new(true).open(root.join("book.json")).and_then(|mut f| f.write_all(serde_json::to_string_pretty(&manifest).unwrap().as_bytes())).map_err(|e| e.to_string())?;
        fs::OpenOptions::new().write(true).create_new(true).open(root.join("book.css")).and_then(|mut f| f.write_all(stylesheet.replace("{{pageSize}}",size).as_bytes())).map_err(|e| e.to_string())?;
        load(&root)
    })();
    result.map_err(|e| format!("Creation incomplete at {}: {e}. Existing files were not overwritten; inspect the new folder before retrying.",root.display()))
}
#[tauri::command]
pub async fn create_book(title: String, author: String, template: String, page_size: String) -> Result<Option<Loaded>, String> {
    let selected = rfd::AsyncFileDialog::new().set_title("Choose parent folder for new book").pick_folder().await;
    selected.map(|folder| create_package(folder.path(), &title, &author, &template, &page_size)).transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn creates_package_without_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let loaded = create_package(dir.path(), "Player Handbook", "Author", "blank", "a4").unwrap();
        assert_eq!(loaded.book.id, "player-handbook");
        assert!(dir.path().join("player-handbook/artwork/frames").is_dir());
        assert!(loaded.stylesheet.contains("A4"));
        assert!(create_package(dir.path(), "Player Handbook", "Other", "blank", "letter").is_err());
        assert!(fs::read_to_string(dir.path().join("player-handbook/book.json")).unwrap().contains("Author"));
    }
    #[test] fn rejects_traversal() {
        let dir = tempfile::tempdir().unwrap();
        assert!(resolve(dir.path(), "../outside.md").is_err());
    }
    #[test] fn rejects_external_change() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("book.json"), r#"{"schemaVersion":1,"id":"test","title":"Test","css":"book.css","sections":[{"path":"a.md","type":"chapter"}]}"#).unwrap();
        fs::write(dir.path().join("book.css"), "").unwrap();
        fs::write(dir.path().join("a.md"), "external").unwrap();
        assert!(save_source(dir.path().to_string_lossy().into(), "a.md".into(), "old".into(), "new".into()).is_err());
        assert_eq!(fs::read_to_string(dir.path().join("a.md")).unwrap(), "external");
    }
}
