//! What a site is built with, read from the files in its folder, so that the
//! app can show the framework's logo beside the site. Mostly the presence
//! of well-known files tells; only a Node project's `package.json` is read,
//! for its framework.

use std::path::Path;

/// The framework or language of the site in `folder`, as a logo name
/// (`laravel`, `wordpress`, `symfony`, `drupal`, `codeigniter`, `nodedotjs`,
/// `python`, `php`, `html5`), or none for a folder with nothing telling.
/// Frameworks come before the language they are written in.
pub fn detect(folder: &Path) -> Option<&'static str> {
    let has = |path: &str| folder.join(path).exists();
    let checks: [(&'static str, &[&str]); 10] = [
        // Before PHP: phpMyAdmin is a PHP folder too.
        ("phpmyadmin", &["libraries/vendor_config.php"]),
        ("laravel", &["artisan"]),
        (
            "wordpress",
            &["wp-config.php", "wp-load.php", "public/wp-load.php"],
        ),
        ("symfony", &["symfony.lock", "config/bundles.php"]),
        (
            "drupal",
            &["core/lib/Drupal.php", "web/core/lib/Drupal.php"],
        ),
        ("codeigniter", &["spark", "system/CodeIgniter.php"]),
        ("nodedotjs", &["package.json"]),
        (
            "python",
            &["manage.py", "requirements.txt", "pyproject.toml"],
        ),
        ("php", &["composer.json", "index.php", "public/index.php"]),
        ("html5", &["index.html", "public/index.html"]),
    ];
    let found = checks
        .into_iter()
        .find(|(_, files)| files.iter().any(|file| has(file)))
        .map(|(name, _)| name);
    // Next.js, Nuxt, Astro and Vite projects by their dependencies.
    match found {
        Some("nodedotjs") => crate::apps::framework(folder).or(found),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::detect;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// A folder under the workspace's `target/`, emptied first.
    fn scratch(name: &str) -> PathBuf {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/tmp")
            .join(format!("haskone-frameworks-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn site(name: &str, files: &[&str]) -> Option<&'static str> {
        let dir = scratch(name);
        for file in files {
            let path = dir.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let found = detect(&dir);
        let _ = fs::remove_dir_all(&dir);
        found
    }

    #[test]
    fn names_a_site_by_its_framework_before_its_language() {
        assert_eq!(
            site("laravel", &["artisan", "composer.json", "public/index.php"]),
            Some("laravel")
        );
        assert_eq!(
            site("wordpress", &["wp-config.php", "index.php"]),
            Some("wordpress")
        );
        assert_eq!(
            site("symfony", &["config/bundles.php", "composer.json"]),
            Some("symfony")
        );
        assert_eq!(site("drupal", &["web/core/lib/Drupal.php"]), Some("drupal"));
        assert_eq!(site("ci", &["spark", "composer.json"]), Some("codeigniter"));
        assert_eq!(
            site("node", &["package.json", "index.html"]),
            Some("nodedotjs")
        );
        assert_eq!(site("python", &["manage.py"]), Some("python"));
        assert_eq!(site("php", &["index.php"]), Some("php"));
        assert_eq!(site("static", &["index.html"]), Some("html5"));
        assert_eq!(site("empty", &[]), None);
    }
}
