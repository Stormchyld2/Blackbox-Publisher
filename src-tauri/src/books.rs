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
#[cfg(test)]
mod tests {
    use super::*;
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
