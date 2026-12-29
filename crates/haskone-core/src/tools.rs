//! The tools the catalog installs beside the servers: phpMyAdmin, served as
//! the built-in site `phpmyadmin` on the stack's own PHP, and Composer, run
//! with the stack's PHP through `bin\composer.cmd` (and `bin\php.cmd` for
//! PHP itself). Each start writes phpMyAdmin's settings file and the two
//! command files, so they follow the stack's database port and PHP.

use std::fs;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::CONFIG_FILE;
use crate::catalog::compare_versions;

/// phpMyAdmin's catalog id, `bin/` folder and site name.
pub const PHPMYADMIN: &str = "phpmyadmin";
/// Composer's catalog id and `bin/` folder.
pub const COMPOSER: &str = "composer";
/// The first line of the files the stack writes; a file without it was
/// made by the user and is left alone.
const MARK: &str = concat!("Written by ", haskone_brand::product!(), " on every start");
/// The marks under earlier product names (Yankhara until 2026-12-24, and
/// haskone for a brand built from it): files written then are still the
/// stack's.
const EARLIER_MARKS: [&str; 2] = [
    "Written by Yankhara on every start",
    "Written by haskone on every start",
];

/// The newest install in `bin/<folder>/` that holds `file`; hidden folders
/// (an install under way) are left out.
pub fn newest(bin: &Path, folder: &str, file: &str) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(bin.join(folder))
        .ok()?
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .filter(|p| {
            !p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        })
        .filter(|p| p.join(file).is_file())
        .collect();
    found.sort_by(|a, b| compare_versions(&b.to_string_lossy(), &a.to_string_lossy()));
    found.into_iter().next()
}

/// The installed phpMyAdmin, when there is one.
pub fn phpmyadmin(bin: &Path) -> Option<PathBuf> {
    newest(bin, PHPMYADMIN, "index.php")
}

/// The installed Composer program, when there is one.
pub fn composer(bin: &Path) -> Option<PathBuf> {
    newest(bin, COMPOSER, "composer.phar").map(|home| home.join("composer.phar"))
}

/// A PHP single-quoted string.
fn php_string(text: &str) -> String {
    format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// phpMyAdmin's `config.inc.php`: the stack's database on `port`, signed
/// in with a database account (root without a password, as the stack sets
/// it up), cookies sealed with `secret` (32 characters), files in `tmp`.
pub fn phpmyadmin_config(port: u16, secret: &str, tmp: &Path) -> String {
    let tmp = tmp.to_string_lossy().replace('\\', "/");
    format!(
        "<?php\n\
         // {MARK}; change {CONFIG_FILE} instead.\n\
         // Remove this first line to keep your own changes: the file is then left alone.\n\
         declare(strict_types=1);\n\n\
         $cfg['blowfish_secret'] = {};\n\
         $i = 1;\n\
         $cfg['Servers'][$i]['auth_type'] = 'cookie';\n\
         $cfg['Servers'][$i]['host'] = '127.0.0.1';\n\
         $cfg['Servers'][$i]['port'] = '{port}';\n\
         $cfg['Servers'][$i]['compress'] = false;\n\
         $cfg['Servers'][$i]['AllowNoPassword'] = true;\n\
         $cfg['TempDir'] = {};\n\
         $cfg['UploadDir'] = '';\n\
         $cfg['SaveDir'] = '';\n\
         $cfg['VersionCheck'] = false;\n",
        php_string(secret),
        php_string(&tmp),
    )
}

/// The secret phpMyAdmin seals its cookies with, kept in `file` so that a
/// restart does not sign everyone out; made on first use.
pub fn secret(file: &Path) -> std::io::Result<String> {
    if let Ok(text) = fs::read_to_string(file) {
        let text = text.trim();
        if text.len() == 32 {
            return Ok(text.to_owned());
        }
    }
    let mut hasher = Sha256::new();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    hasher.update(now.as_nanos().to_le_bytes());
    hasher.update(std::process::id().to_le_bytes());
    hasher.update(file.to_string_lossy().as_bytes());
    // The address of a fresh allocation adds what the clock does not.
    let probe = Box::new(0u8);
    hasher.update((std::ptr::from_ref(probe.as_ref()) as usize).to_le_bytes());
    let secret: String = hasher
        .finalize()
        .iter()
        .take(16)
        .map(|b| format!("{b:02x}"))
        .collect();
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(file, &secret)?;
    Ok(secret)
}

/// Writes `text` to `path` unless the file there is the user's (it lacks
/// the stack's mark) or already says it.
pub fn write_marked(path: &Path, text: &str) -> std::io::Result<()> {
    match fs::read_to_string(path) {
        Ok(now)
            if now == text
                || !(now.contains(MARK) || EARLIER_MARKS.iter().any(|mark| now.contains(mark))) =>
        {
            Ok(())
        }
        _ => fs::write(path, text),
    }
}

/// A `.cmd` file that runs `program` with `first` before the arguments it
/// is given, PHP's settings from `ini`.
fn command_file(php: &Path, ini: &Path, first: Option<&Path>) -> String {
    // `%` would be read as a variable in a command file.
    let quote = |path: &Path| format!("\"{}\"", path.display().to_string().replace('%', "%%"));
    let mut line = format!("{} -c {}", quote(php), quote(ini));
    if let Some(first) = first {
        line.push(' ');
        line.push_str(&quote(first));
    }
    format!("@echo off\r\nrem {MARK}.\r\n{line} %*\r\n")
}

/// `bin\php.cmd` and, with Composer installed, `bin\composer.cmd`: PHP and
/// Composer from a terminal, with the stack's PHP and its settings. Put
/// the stack's `bin` folder on PATH to run them by name.
pub fn write_commands(bin: &Path, php_home: &Path, ini: &Path) -> std::io::Result<()> {
    let php = php_home.join("php.exe");
    if !php.is_file() {
        return Ok(());
    }
    fs::create_dir_all(bin)?;
    write_marked(&bin.join("php.cmd"), &command_file(&php, ini, None))?;
    if let Some(composer) = composer(bin) {
        write_marked(
            &bin.join("composer.cmd"),
            &command_file(&php, ini, Some(&composer)),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("haskone-tools-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_newest_install_with_its_program_and_not_one_under_way() {
        let bin = temp("newest");
        for (folder, file) in [
            ("phpmyadmin-5.2.1", "index.php"),
            ("phpmyadmin-5.2.10", "index.php"),
            (".phpmyadmin-6.0.0.partial", "index.php"),
            ("phpmyadmin-9", "readme"),
        ] {
            let dir = bin.join(PHPMYADMIN).join(folder);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(file), "").unwrap();
        }
        assert_eq!(
            phpmyadmin(&bin),
            Some(bin.join(PHPMYADMIN).join("phpmyadmin-5.2.10"))
        );
        assert_eq!(composer(&bin), None);
        let _ = fs::remove_dir_all(&bin);
    }

    #[test]
    fn the_settings_follow_the_port_and_keep_a_stable_secret() {
        let dir = temp("secret");
        let file = dir.join("etc").join("phpmyadmin-secret");
        let first = secret(&file).unwrap();
        assert_eq!(first.len(), 32);
        assert_eq!(secret(&file).unwrap(), first, "kept between starts");
        let config = phpmyadmin_config(13307, &first, Path::new(r"D:\Stack\tmp\phpmyadmin"));
        assert!(config.contains("['port'] = '13307'"));
        assert!(config.contains("'D:/Stack/tmp/phpmyadmin'"));
        assert!(config.contains(&format!("'{first}'")));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_without_the_mark_is_the_users_and_left_alone() {
        let dir = temp("mark");
        let path = dir.join("config.inc.php");
        write_marked(&path, &format!("// {}\nA", EARLIER_MARKS[0])).unwrap();
        write_marked(&path, &format!("// {MARK}\nB")).unwrap();
        assert!(fs::read_to_string(&path).unwrap().ends_with('B'));
        fs::write(&path, "mine").unwrap();
        write_marked(&path, &format!("// {MARK}\nC")).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "mine");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn command_files_run_the_stacks_php_with_its_settings() {
        let text = command_file(
            Path::new(r"D:\S\bin\php\php-8.4\php.exe"),
            Path::new(r"D:\S\etc\php\php.ini"),
            Some(Path::new(
                r"D:\S\bin\composer\composer-2.11.4\composer.phar",
            )),
        );
        assert!(text.contains(
            r#""D:\S\bin\php\php-8.4\php.exe" -c "D:\S\etc\php\php.ini" "D:\S\bin\composer\composer-2.11.4\composer.phar" %*"#
        ));
        assert!(text.starts_with("@echo off\r\n"));
    }
}
