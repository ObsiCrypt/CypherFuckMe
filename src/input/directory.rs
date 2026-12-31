// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Recursive raw-byte collection for V2 directory operations.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

#[cfg(test)]
pub fn read_directory(root: &Path, output: &Path) -> Result<Vec<u8>, String> {
    read_directory_with_cancel(root, output, || false)
}

pub fn validate_directory_root(root: &Path) -> Result<(), String> {
    match fs::metadata(root) {
        Ok(metadata) if metadata.is_dir() => Ok(()),
        Ok(_) => Err(format!(
            "Input path is not a directory: '{}'",
            root.display()
        )),
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => Ok(()),
        Err(error) => Err(format!(
            "Could not access input directory '{}': {error}",
            root.display()
        )),
    }
}

pub fn validate_nonempty_directory(root: &Path, output: &Path) -> Result<(), String> {
    let canonical_root = match fs::canonicalize(root) {
        Ok(path) => path,
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => return Ok(()),
        Err(error) => {
            return Err(format!(
                "Could not access input directory '{}': {error}",
                root.display()
            ));
        }
    };
    if !canonical_root.is_dir() {
        return Err(format!(
            "Input path is not a directory: '{}'",
            root.display()
        ));
    }

    let output_file = canonical_output_file(output);
    let output_directory = canonical_output_directory(output)
        .filter(|directory| directory != &canonical_root && directory.starts_with(&canonical_root));
    let mut ancestors = Vec::new();
    if contains_nonempty_file(
        &canonical_root,
        &canonical_root,
        output_file.as_deref(),
        output_directory.as_deref(),
        &mut ancestors,
    )? {
        Ok(())
    } else {
        Err("Empty input is not allowed.".to_owned())
    }
}

fn contains_nonempty_file(
    directory: &Path,
    root: &Path,
    output_file: Option<&Path>,
    output_directory: Option<&Path>,
    ancestors: &mut Vec<PathBuf>,
) -> Result<bool, String> {
    let canonical_directory = match fs::canonicalize(directory) {
        Ok(path) => path,
        Err(_) => return Ok(true),
    };
    if !canonical_directory.starts_with(root) {
        return Ok(false);
    }
    if output_directory
        .is_some_and(|output| output != root && canonical_directory.starts_with(output))
    {
        return Ok(false);
    }
    if ancestors.contains(&canonical_directory) {
        return Ok(false);
    }

    ancestors.push(canonical_directory);
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(_) => {
            ancestors.pop();
            return Ok(true);
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                ancestors.pop();
                return Ok(true);
            }
        };
        let path = entry.path();
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(_)
                if fs::symlink_metadata(&path)
                    .is_ok_and(|metadata| metadata.file_type().is_symlink()) =>
            {
                continue;
            }
            Err(_) => {
                ancestors.pop();
                return Ok(true);
            }
        };
        let canonical = match fs::canonicalize(&path) {
            Ok(path) => path,
            Err(_) => continue,
        };
        if !canonical.starts_with(root) || output_file.is_some_and(|output| canonical == output) {
            continue;
        }
        if output_directory.is_some_and(|output| output != root && canonical.starts_with(output)) {
            continue;
        }

        if metadata.is_dir() {
            if contains_nonempty_file(&path, root, output_file, output_directory, ancestors)? {
                ancestors.pop();
                return Ok(true);
            }
        } else if metadata.is_file() && metadata.len() > 0 {
            ancestors.pop();
            return Ok(true);
        }
    }

    ancestors.pop();
    Ok(false)
}

pub fn read_directory_with_cancel<C: FnMut() -> bool>(
    root: &Path,
    output: &Path,
    mut is_cancelled: C,
) -> Result<Vec<u8>, String> {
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

    let canonical_output_file = canonical_output_file(output);
    let canonical_output_directory = canonical_output_directory(output)
        .filter(|directory| directory != &canonical_root && directory.starts_with(&canonical_root));
    let mut aggregate = Vec::new();
    let mut ancestors = Vec::new();
    collect(
        &canonical_root,
        &canonical_root,
        canonical_output_file.as_deref(),
        canonical_output_directory.as_deref(),
        &mut ancestors,
        &mut aggregate,
        true,
        &mut is_cancelled,
    )?;

    if aggregate.is_empty() {
        return Err("Empty input is not allowed.".to_owned());
    }
    Ok(aggregate)
}

fn canonical_output_file(output: &Path) -> Option<PathBuf> {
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

fn canonical_output_directory(output: &Path) -> Option<PathBuf> {
    let parent = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::canonicalize(parent).ok()
}

#[allow(clippy::too_many_arguments)]
fn collect(
    directory: &Path,
    root: &Path,
    output_file: Option<&Path>,
    output_directory: Option<&Path>,
    ancestors: &mut Vec<PathBuf>,
    aggregate: &mut Vec<u8>,
    is_root: bool,
    is_cancelled: &mut impl FnMut() -> bool,
) -> Result<(), String> {
    if is_cancelled() {
        return Err("Operation cancelled by user.".to_owned());
    }
    let canonical_directory = fs::canonicalize(directory).map_err(|error| {
        format!(
            "Could not resolve directory '{}': {error}",
            directory.display()
        )
    })?;

    if !canonical_directory.starts_with(root) {
        return Ok(());
    }
    if output_directory.is_some_and(|excluded| canonical_directory.starts_with(excluded)) {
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
        if is_cancelled() {
            return Err("Operation cancelled by user.".to_owned());
        }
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
        if output_file.is_some_and(|file| canonical == file)
            || output_directory.is_some_and(|excluded| canonical.starts_with(excluded))
        {
            continue;
        }

        if metadata.is_dir() {
            if ancestors.contains(&canonical) {
                continue;
            }
            collect(
                &path,
                root,
                output_file,
                output_directory,
                ancestors,
                aggregate,
                false,
                is_cancelled,
            )?;
        } else if metadata.is_file() {
            let mut file = File::open(&path).map_err(|error| {
                format!("Could not read input file '{}': {error}", path.display())
            })?;
            let mut buffer = [0u8; 64 * 1024];
            loop {
                if is_cancelled() {
                    return Err("Operation cancelled by user.".to_owned());
                }
                let count = file.read(&mut buffer).map_err(|error| {
                    format!("Could not read input file '{}': {error}", path.display())
                })?;
                if count == 0 {
                    break;
                }
                aggregate.extend_from_slice(&buffer[..count]);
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
    fn v2_flat_folder_input_prints_aggregated_binary_to_terminal() {
        let root = temp_dir("v2-flat-binary");
        fs::write(root.join("source.bin"), [0x41, 0x42]).unwrap();

        let output = root.join("results").join("folder.cypherfuckme");
        let bytes = read_directory(&root, &output).expect("folder bytes should aggregate");
        let binary = bytes
            .iter()
            .map(|byte| format!("{byte:08b}"))
            .collect::<String>();

        println!("V2 FOLDER INPUT — BYTE AGGREGATION");
        println!("Aggregated bytes (hex): {:02X?}", bytes);
        println!("Aggregated binary stream: {binary}");

        assert_eq!(bytes, vec![0x41, 0x42]);
        assert_eq!(binary, "0100000101000010");

        fs::remove_dir_all(root).unwrap();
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
    #[test]
    fn v2_nested_tree_prints_flat_aggregate_and_excludes_results_directory() {
        let root = temp_dir("v2-nested-tree");
        fs::create_dir_all(root.join("nested").join("deep")).unwrap();
        fs::create_dir_all(root.join("results")).unwrap();
        fs::write(root.join("root.bin"), [0x41]).unwrap();
        fs::write(root.join("nested").join("middle.bin"), [0x42]).unwrap();
        fs::write(root.join("nested").join("deep").join(".hidden"), [0x43]).unwrap();
        fs::write(root.join("empty.bin"), []).unwrap();
        fs::write(root.join("results").join("previous-result"), [0x44]).unwrap();

        let output = root.join("results").join("tree.cypherfuckme");
        let bytes = read_directory(&root, &output).expect("nested tree should aggregate");
        let mut sorted = bytes.clone();
        sorted.sort_unstable();
        let binary = bytes
            .iter()
            .map(|byte| format!("{byte:08b}"))
            .collect::<String>();

        println!("V2 DIRECTORY TREE — FLAT AGGREGATION");
        println!("Aggregated bytes (hex): {bytes:02X?}");
        println!("Aggregated binary stream: {binary}");

        assert_eq!(sorted, vec![0x41, 0x42, 0x43]);
        assert!(!bytes.contains(&0x44));

        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn v2_collection_preserves_source_files_and_counts_internal_link_duplicates() {
        #[cfg(unix)]
        use std::os::unix::fs::symlink;

        let root = temp_dir("v2-preserve-and-duplicate");
        let source = root.join("source.bin");
        let original = vec![0x10, 0x20, 0x30, 0x40];
        fs::write(&source, &original).unwrap();

        #[cfg(unix)]
        symlink(&source, root.join("internal-alias.bin")).unwrap();

        let output = root.join("results").join("result.cypherfuckme");
        let bytes = read_directory(&root, &output).expect("tree should aggregate");

        let expected_len = if cfg!(unix) {
            original.len() * 2
        } else {
            original.len()
        };
        assert_eq!(bytes.len(), expected_len);
        assert_eq!(fs::read(&source).unwrap(), original);

        #[cfg(unix)]
        assert_eq!(bytes.iter().filter(|byte| **byte == 0x10).count(), 2);

        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn v2_skips_broken_internal_and_external_symbolic_links() {
        use std::os::unix::fs::symlink;

        let root = temp_dir("v2-broken-links");
        let outside = temp_dir("v2-broken-links-outside");
        fs::write(root.join("valid.bin"), [0x51]).unwrap();
        fs::write(outside.join("external.bin"), [0x52]).unwrap();
        symlink(root.join("missing.bin"), root.join("broken-link")).unwrap();
        symlink(outside.join("external.bin"), root.join("external-link")).unwrap();

        let bytes = read_directory(&root, &root.join("results").join("result.cypherfuckme"))
            .expect("valid file should remain processable");
        assert_eq!(bytes, vec![0x51]);

        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn v2_skips_an_inaccessible_nested_directory_and_continues() {
        use std::os::unix::fs::PermissionsExt;

        let root = temp_dir("v2-inaccessible-directory");
        let restricted = root.join("restricted");
        fs::create_dir(&restricted).unwrap();
        fs::write(restricted.join("hidden.bin"), [0x61]).unwrap();
        fs::write(root.join("readable.bin"), [0x62]).unwrap();
        fs::set_permissions(&restricted, fs::Permissions::from_mode(0o000)).unwrap();

        if fs::read_dir(&restricted).is_ok() {
            fs::set_permissions(&restricted, fs::Permissions::from_mode(0o700)).unwrap();
            fs::remove_dir_all(root).unwrap();
            return;
        }

        let result = read_directory(&root, &root.join("results").join("tree.cypherfuckme"));
        fs::set_permissions(&restricted, fs::Permissions::from_mode(0o700)).unwrap();
        let bytes = result.expect("an inaccessible nested directory should be skipped");
        assert_eq!(bytes, vec![0x62]);

        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn v2_fails_the_entire_tree_when_an_eligible_file_cannot_be_read() {
        use std::os::unix::fs::PermissionsExt;

        let root = temp_dir("v2-unreadable-file");
        let unreadable = root.join("unreadable.bin");
        fs::write(&unreadable, [0x71]).unwrap();
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();

        if fs::read(&unreadable).is_ok() {
            fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o600)).unwrap();
            fs::remove_dir_all(root).unwrap();
            return;
        }

        let result = read_directory(&root, &root.join("results").join("tree.cypherfuckme"));
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o600)).unwrap();
        let error = result.expect_err("an unreadable eligible file must fail the operation");
        assert!(error.contains("Could not read input file"));

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn v2_directory_collection_supports_immediate_cancellation() {
        let root = temp_dir("v2-directory-cancel");
        fs::write(root.join("source.bin"), [0x41, 0x42]).unwrap();

        let error = read_directory_with_cancel(
            &root,
            &root.join("results").join("tree.cypherfuckme"),
            || true,
        )
        .expect_err("cancelled collection must stop immediately");

        assert_eq!(error, "Operation cancelled by user.");
        fs::remove_dir_all(root).unwrap();
    }
}
