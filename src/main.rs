use std::{env, fs, path::{Path, PathBuf}, process};
use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, Parser, Tag};
use walkdir::WalkDir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::args_os().nth(1).unwrap_or_else(|| ".".into()));
    let mut missing = false;
    for entry in WalkDir::new(root).follow_links(false) {
        let entry = entry?;
        let path = entry.path();
        if !entry.file_type().is_file() || !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("md")) { continue; }
        let markdown = fs::read_to_string(path)?;
        for event in Parser::new(&markdown) {
            let destination = match event {
                Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => dest_url,
                _ => continue,
            };
            let target = destination.split(['#', '?']).next().unwrap_or("");
            if target.is_empty() || target.starts_with('/') || target.starts_with("//") || target.contains(':') { continue; }
            let decoded = percent_decode_str(target).decode_utf8()?;
            let resolved = path.parent().unwrap_or(Path::new(".")).join(decoded.as_ref());
            if !resolved.exists() {
                println!("{}: {}", path.display(), destination);
                missing = true;
            }
        }
    }
    if missing { process::exit(1); }
    println!("No broken local links found.");
    Ok(())
}
