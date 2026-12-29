//! A new, empty project: a folder in the projects folder with a starter
//! page, which the stack serves at once as `<name>.<domain>` like any other
//! folder there (`crate::sites`).

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

/// Why a project could not be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The name is not one web address label: lowercase letters, digits
    /// and hyphens, up to 63, not starting or ending with a hyphen.
    BadName,
    /// A file or folder of that name is in the projects folder already.
    Exists,
    /// The folder or its page could not be written; the system's reason.
    Write(String),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refused::BadName => f.write_str(
                "A build name uses lowercase letters, digits and hyphens (up to 63), and does not start or end with a hyphen.",
            ),
            Refused::Exists => f.write_str("The builds folder already has a folder of that name."),
            Refused::Write(reason) => write!(f, "The build could not be made: {reason}"),
        }
    }
}

/// Whether `name` can name a project: it becomes the first label of the
/// project's address, so it follows the rules for one.
pub fn valid_name(name: &str) -> bool {
    (1..=63).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !name.starts_with('-')
        && !name.ends_with('-')
}

/// The starter page: says the project works and where to put its files.
fn starter(name: &str) -> String {
    format!(
        "<?php\n\
         // The starting page of {name}. Replace it with your project.\n\
         ?><!doctype html>\n\
         <html lang=\"en\">\n\
         <head>\n\
         <meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>{name}</title>\n\
         <style>\n\
         body {{ font-family: system-ui, sans-serif; max-width: 40rem; margin: 4rem auto; padding: 0 1rem; line-height: 1.5; }}\n\
         code {{ background: rgba(127, 127, 127, .15); padding: .1rem .3rem; border-radius: .25rem; }}\n\
         </style>\n\
         </head>\n\
         <body>\n\
         <h1>{name}</h1>\n\
         <p>This build works. It runs PHP <?= htmlspecialchars(PHP_VERSION) ?>.</p>\n\
         <p>Put your files in this build's folder; <code>index.php</code> is this page.</p>\n\
         </body>\n\
         </html>\n"
    )
}

/// Makes the project `name` in `projects`: its folder and a starter
/// `index.php`. Never replaces anything there.
pub fn create(projects: &Path, name: &str) -> Result<PathBuf, Refused> {
    let name = name.trim();
    if !valid_name(name) {
        return Err(Refused::BadName);
    }
    let folder = projects.join(name);
    if folder.exists() {
        return Err(Refused::Exists);
    }
    fs::create_dir_all(projects).map_err(|e| Refused::Write(e.kind().to_string()))?;
    // `create_dir` fails when another program made it meanwhile.
    fs::create_dir(&folder).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => Refused::Exists,
        kind => Refused::Write(kind.to_string()),
    })?;
    fs::write(folder.join("index.php"), starter(name))
        .map_err(|e| Refused::Write(e.kind().to_string()))?;
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use super::{Refused, create, valid_name};
    use std::fs;

    #[test]
    fn names_follow_the_rules_for_an_address_label() {
        for good in ["shop", "contoso-shop", "app2", "a", &"x".repeat(63)] {
            assert!(valid_name(good), "{good}");
        }
        for bad in [
            "",
            "Shop",
            "my shop",
            "-shop",
            "shop-",
            "shop.test",
            "café",
            "../up",
            &"x".repeat(64),
        ] {
            assert!(!valid_name(bad), "{bad}");
        }
    }

    #[test]
    fn makes_the_folder_and_its_page_and_never_replaces_one() {
        let projects =
            std::env::temp_dir().join(format!("haskone-new-project-{}", std::process::id()));
        let _ = fs::remove_dir_all(&projects);

        let folder = create(&projects, " contoso-shop ").unwrap();
        assert_eq!(folder, projects.join("contoso-shop"));
        let page = fs::read_to_string(folder.join("index.php")).unwrap();
        assert!(page.starts_with("<?php"));
        assert!(page.contains("<title>contoso-shop</title>"));

        fs::write(folder.join("index.php"), "mine").unwrap();
        assert_eq!(create(&projects, "contoso-shop"), Err(Refused::Exists));
        assert_eq!(
            fs::read_to_string(folder.join("index.php")).unwrap(),
            "mine"
        );
        assert_eq!(create(&projects, "Contoso Shop"), Err(Refused::BadName));

        fs::remove_dir_all(&projects).unwrap();
    }
}
