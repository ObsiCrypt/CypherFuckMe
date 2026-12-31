// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Recursive raw-byte collection for V2 directory operations.

use std::fs;
use std::path::{Path, PathBuf};

pub fn read_directory(root: &Path, output: &Path) -> Result<Vec<u8>, String> {
    let canonical_root = fs::canonicalize(root).map_err(|error| {
        format!(
            "Could not access input directory '{}': {error}",
            root.display()
        )
    })?;
    if !canonical_root.is_dir() {
        return Err(format!(
            "Input path is not a directory: '{}'",
            root.display()
        ));
    }

    let canonical_output = canonical_output_path(output);
    let mut aggregate = Vec::new();
    let mut ancestors = Vec::new();
    collect(
        &canonical_root,
        &canonical_root,
        canonical_output.as_deref(),
        &mut ancestors,
        &mut aggregate,
        true,
    )?;

    if aggregate.is_empty() {
        return Err("Empty input is not allowed.".to_owned());
    }
    Ok(aggregate)
}

fn canonical_output_path(output: &Path) -> Option<PathBuf> {
    if output.exists() {
        return fs::canonicalize(output).ok();
    }
    let parent = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = output.file_name()?;
    Some(fs::canonicalize(parent).ok()?.join(name))
}

fn collect(
    directory: &Path,
    root: &Path,
    output: Option<&Path>,
    ancestors: &mut Vec<PathBuf>,
    aggregate: &mut Vec<u8>,
    is_root: bool,
) -> Result<(), String> {
    let canonical_directory = fs::canonicalize(directory).map_err(|error| {
        format!(
            "Could not resolve directory '{}': {error}",
            directory.display()
        )
    })?;

    if !canonical_directory.starts_with(root) {
        return Ok(());
    }
    if output.is_some_and(|excluded| {
        canonical_directory == excluded || canonical_directory.starts_with(excluded)
    }) {
        return Ok(());
    }
    if ancestors.contains(&canonical_directory) {
        return Ok(());
    }

    ancestors.push(canonical_directory);
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(_) if !is_root => {
            ancestors.pop();
            return Ok(());
        }
        Err(error) => {
            ancestors.pop();
            return Err(format!(
                "Could not read input directory '{}': {error}",
                directory.display()
            ));
        }
    };

    for entry in entries {
        let entry = entry.map_err(|error| {
            format!(
                "Could not enumerate directory '{}': {error}",
                directory.display()
            )
        })?;
        let path = entry.path();
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(_) if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) => {
                // Broken or inaccessible links are not eligible input.
                continue;
            }
            Err(error) => {
                return Err(format!(
                    "Could not inspect input '{}': {error}",
                    path.display()
                ));
            }
        };

        let canonical = match fs::canonicalize(&path) {
            Ok(path) => path,
            Err(_) => continue,
        };
        if !canonical.starts_with(root) {
            continue;
        }
        if output.is_some_and(|excluded| canonical == excluded || canonical.starts_with(excluded)) {
            continue;
        }

        if metadata.is_dir() {
            if ancestors.contains(&canonical) {
                continue;
            }
            collect(&path, root, output, ancestors, aggregate, false)?;
        } else if metadata.is_file() {
            let bytes = fs::read(&path).map_err(|error| {
                format!("Could not read input file '{}': {error}", path.display())
            })?;
            if !bytes.is_empty() {
                aggregate.extend_from_slice(&bytes);
            }
        }
    }

    ancestors.pop();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(label: &str) -> PathBuf {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("cfm-{label}-{id}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn recursively_aggregates_raw_file_bytes_and_ignores_empty_files() {
        let root = temp_dir("directory");
        fs::create_dir(root.join("nested")).unwrap();
        fs::write(root.join("a.bin"), [0x00, 0xFF]).unwrap();
        fs::write(root.join("nested").join(".hidden"), [0x41]).unwrap();
        fs::write(root.join("empty"), []).unwrap();

        let output = root.join("out").join("result.cypherfuckme");
        let bytes = read_directory(&root, &output).unwrap();
        assert_eq!(bytes.len(), 3);
        assert!(bytes.contains(&0x00) && bytes.contains(&0xFF) && bytes.contains(&0x41));
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn follows_internal_file_links_but_skips_external_links_and_loops() {
        use std::os::unix::fs::symlink;
        let root = temp_dir("links");
        let outside = temp_dir("outside");
        fs::write(root.join("source"), [0x41]).unwrap();
        fs::write(outside.join("external"), [0x42]).unwrap();
        symlink(root.join("source"), root.join("alias")).unwrap();
        symlink(outside.join("external"), root.join("external-link")).unwrap();
        symlink(&root, root.join("loop")).unwrap();

        let bytes = read_directory(&root, &root.join("result.cypherfuckme")).unwrap();
        assert_eq!(bytes.len(), 2);
        assert!(bytes.iter().all(|byte| *byte == 0x41));

        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

    #[test]
    fn excludes_an_existing_output_file_from_the_input_tree() {
        let root = temp_dir("exclude-output");
        fs::create_dir(root.join("out")).unwrap();
        fs::write(root.join("source"), [0x41]).unwrap();
        let output = root.join("out").join("result.cypherfuckme");
        fs::write(&output, [0x42, 0x43]).unwrap();

        let bytes = read_directory(&root, &output).unwrap();
        assert_eq!(bytes, vec![0x41]);

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_a_tree_with_no_nonempty_files() {
        let root = temp_dir("empty-tree");
        fs::write(root.join("empty"), []).unwrap();
        let error = read_directory(&root, &root.join("result.cypherfuckme")).unwrap_err();
        assert_eq!(error, "Empty input is not allowed.");
        fs::remove_dir_all(root).unwrap();
    }
}
