//! The product's identity: name, identifier, publisher, links and logo.
//!
//! The values come from `brands/<brand>/brand.json`, chosen at build time with
//! the `HASKONE_BRAND` environment variable (default `haskone`). The build
//! fails with a list of problems when the brand file is not valid. The brand
//! cannot change at run time, so a modified file cannot redirect the program
//! (docs/project/branding-and-theming.md).
pub mod model;

/// The project this one is built on, credited in the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Upstream {
    pub name: &'static str,
    pub repository: &'static str,
}

/// A community destination the About page lists; a brand may have none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommunityLink {
    pub id: &'static str,
    /// Shown as is, for example "Discord".
    pub title: &'static str,
    pub url: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/brand.rs"));

/// The program's file name: `<stem>.exe`.
pub const EXE: &str = concat!(stem!(), ".exe");

#[cfg(test)]
mod tests {
    use super::*;
    use model::BrandFile;

    fn sample() -> BrandFile {
        serde_json::from_str(BRAND_JSON).expect("the built brand parses")
    }

    #[test]
    fn built_brand_is_valid_and_matches_the_constants() {
        let brand = sample();
        assert_eq!(brand.problems(), Vec::<String>::new());
        assert_eq!(brand.product_name, PRODUCT_NAME);
        assert_eq!(brand.identifier, IDENTIFIER);
        assert_eq!(brand.community.len(), COMMUNITY.len());
        assert!(model::valid_brand_name(BRAND));
        assert!(LOGO_SVG.contains("<svg"));
        assert_eq!(product!(), PRODUCT_NAME);
        // icons.mjs output: an icon directory (reserved 0, type 1) and a PNG.
        assert_eq!(ICON_ICO[..4], [0, 0, 1, 0]);
        assert!(ICON_PNG_32.starts_with(b"\x89PNG"));
        assert!(LOGO_MASTERS.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(LOGO_MASTERS.iter().all(|(_, svg)| svg.starts_with(b"<svg")));
        assert_eq!(stem!(), EXECUTABLE);
        assert_eq!(identifier!(), IDENTIFIER);
        assert_eq!(token!(), model::token(PRODUCT_NAME));
        assert_eq!(EXE, format!("{EXECUTABLE}.exe"));
        // A name built at compile time from the macros.
        assert_eq!(
            concat!(token!(), "Privileged"),
            format!("{}Privileged", token!())
        );
    }

    #[test]
    fn invalid_values_are_reported() {
        let mut brand = sample();
        brand.product_name = " ".into();
        brand.identifier = "../escape".into();
        brand.executable = "Yank Hara.exe".into();
        brand.homepage = "http://example.com".into();
        brand.logo = "../logo.svg".into();
        brand.community = vec![
            model::CommunityLink {
                id: "chat".into(),
                title: "Chat".into(),
                url: "https://example.com/a".into(),
            },
            model::CommunityLink {
                id: "chat".into(),
                title: "Chat".into(),
                url: "ftp://example.com".into(),
            },
        ];
        brand.updates.pq_required = true;
        brand.updates.pq_pubkeys.clear();
        let problems = brand.problems().join("\n");
        for field in [
            "productName",
            "identifier",
            "executable",
            "homepage",
            "logo",
            "community[1].id",
            "community[1].url",
            "pqRequired",
        ] {
            assert!(
                problems.contains(field),
                "{field} not reported in:\n{problems}"
            );
        }
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let mut value: serde_json::Value = serde_json::from_str(BRAND_JSON).unwrap();
        value["productNmae"] = "typo".into();
        assert!(serde_json::from_value::<BrandFile>(value).is_err());
    }

    #[test]
    fn brand_names_stay_inside_the_brands_folder() {
        for name in ["", "..", "a/b", "a\\b", "Haskone", "-x"] {
            assert!(!model::valid_brand_name(name), "{name}");
        }
        assert!(model::valid_brand_name("haskone"));
        assert!(model::valid_brand_name("my-fork2"));
    }

    /// resources/app.json holds the version, the window and the updater's
    /// keys only: the identity is the brand's alone.
    #[test]
    fn app_manifest_matches_the_default_brand() {
        if BRAND != model::DEFAULT_BRAND {
            return;
        }
        let app: serde_json::Value =
            serde_json::from_str(include_str!("../../../resources/app.json")).unwrap();
        for key in [
            "productName",
            "identifier",
            "publisher",
            "copyright",
            "homepage",
        ] {
            assert!(
                app.get(key).is_none(),
                "resources/app.json repeats the brand's {key}"
            );
        }
        // The updater reads its keys from resources/app.json: a build must
        // not trust keys its brand does not name.
        let brand = sample();
        let updater = &app["updater"];
        assert_eq!(updater["pubkey"], brand.updates.pubkey.as_str());
        assert_eq!(
            updater["pqPubkeys"],
            serde_json::json!(brand.updates.pq_pubkeys)
        );
        assert_eq!(updater["pqRequired"], brand.updates.pq_required);
    }

    #[test]
    fn a_key_needs_a_repository() {
        let mut brand = sample();
        brand.repository.clear();
        brand.updates.pubkey = "key".into();
        assert!(brand.problems().join("\n").contains("updates.pubkey"));
    }
}
