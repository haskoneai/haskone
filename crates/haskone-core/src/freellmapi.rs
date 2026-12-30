//! FreeLLMAPI (github.com/tashfeenahmed/freellmapi), an MIT-licensed router
//! that puts many providers' free tiers behind one OpenAI-compatible `/v1`
//! address, run by the stack once it is installed from the catalog
//! (phase 2, docs/project/network-and-ai.md).
//!
//! Its Windows release is an Electron tray app with the server bundled in
//! `resources/app.asar` as `build/server.mjs`. The stack does not start the
//! tray app: it runs `FreeLLMAPI.exe` with `ELECTRON_RUN_AS_NODE=1`, which
//! makes it plain Node with no window, on a launcher script haskone writes.
//! The launcher calls the bundle's `startServer` the way the desktop app
//! does, on 127.0.0.1, with its database in the stack's `data/freellmapi/`.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::supervisor::Program;

/// Its catalog id and `bin/` folder.
pub const ID: &str = crate::catalog::AI_ROUTER;

/// The program's name among the stack's servers, generic like `database`.
pub const PROGRAM: &str = "ai";

/// The name the interface gives it: the product's own AI router.
pub fn display_name() -> String {
    crate::catalog::ai_router_name()
}

/// The desktop app's own port, which the AI routing section also knows.
pub const DEFAULT_PORT: u16 = 31415;

/// The program in an install folder.
pub const EXE: &str = "FreeLLMAPI.exe";

/// `[ai]` in `haskone.toml` (`[freellmapi]` in files written before).
#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// Whether the stack runs it while it is installed.
    pub enabled: bool,
    pub port: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            port: DEFAULT_PORT,
        }
    }
}

/// The newest install in `bin/freellmapi/`, when there is one.
pub fn home(bin: &Path) -> Option<PathBuf> {
    crate::tools::newest(bin, ID, EXE)
}

/// The dashboard the install serves, unbranded.
pub fn dashboard(home: &Path) -> PathBuf {
    home.join("resources").join("client-dist")
}

/// The branding script and stylesheet laid over the dashboard.
const BRAND_SCRIPT: &str = include_str!("freellmapi/brand.js");
const BRAND_STYLE: &str = include_str!("freellmapi/brand.css");

/// The dashboard's stylesheet with the brand's accent (its theme's, else the
/// product theme's) over the colours written in it.
fn brand_style() -> String {
    use haskone_brand::{ACCENT_DARK, ACCENT_LIGHT, ON_ACCENT_DARK, ON_ACCENT_LIGHT};
    format!(
        "{BRAND_STYLE}:root{{--primary:{ACCENT_LIGHT};--primary-foreground:{ON_ACCENT_LIGHT};--ring:{ACCENT_LIGHT};\
         --sidebar-primary:{ACCENT_LIGHT};--sidebar-primary-foreground:{ON_ACCENT_LIGHT}}}\n\
         .dark{{--primary:{ACCENT_DARK};--primary-foreground:{ON_ACCENT_DARK};--ring:{ACCENT_DARK};\
         --sidebar-primary:{ACCENT_DARK};--sidebar-primary-foreground:{ON_ACCENT_DARK}}}\n"
    )
}

/// Makes `dest` a copy of the install's dashboard in the product's colours,
/// with its name and logo and a light/dark switch (`freellmapi/brand.js`).
/// The install's own files stay as they are. The dashboard is copied again
/// only when the install changed; the branded files are written each time.
pub fn brand_dashboard(home: &Path, dest: &Path) -> std::io::Result<()> {
    use std::fs;
    let source = dashboard(home);
    let stamp = dest.join(".haskone-source");
    let wanted = source.to_string_lossy().into_owned();
    if fs::read_to_string(&stamp).ok().as_deref() != Some(wanted.as_str()) {
        if dest.exists() {
            fs::remove_dir_all(dest)?;
        }
        copy_dir(&source, dest)?;
        fs::write(&stamp, &wanted)?;
    }
    let original = fs::read_to_string(source.join("index.html"))?;
    fs::write(dest.join("index.html"), brand_index(&original))?;
    fs::write(dest.join("haskone-brand.js"), brand_script())?;
    fs::write(dest.join("haskone-brand.css"), brand_style())?;
    fs::write(dest.join("favicon.svg"), haskone_brand::LOGO_SVG)?;
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

/// The dashboard's page with the product's name as its title and the
/// branding loaded after its own styles. The script runs before the
/// dashboard's own (a module, so deferred): it picks the page to open on.
fn brand_index(html: &str) -> String {
    let name: String = display_name()
        .chars()
        .map(|c| match c {
            '&' => "&amp;".to_owned(),
            '<' => "&lt;".to_owned(),
            '>' => "&gt;".to_owned(),
            c => c.to_string(),
        })
        .collect();
    let mut out = match (html.find("<title>"), html.find("</title>")) {
        (Some(start), Some(end)) if start < end => {
            format!(
                "{}<title>{name}</title>{}",
                &html[..start],
                &html[end + 8..]
            )
        }
        _ => html.to_owned(),
    };
    let tags = "<link rel=\"stylesheet\" href=\"/haskone-brand.css\">\n    \
                <script src=\"/haskone-brand.js\"></script>\n  ";
    if let Some(head) = out.find("</head>") {
        out.insert_str(head, tags);
    }
    out
}

fn brand_script() -> String {
    let json = |text: &str| serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into());
    let list = |ids: &[&str]| serde_json::to_string(ids).unwrap_or_else(|_| "[]".into());
    let logos: serde_json::Map<String, serde_json::Value> = crate::ai_logos::LOGOS
        .iter()
        .map(|(name, svg, color)| ((*name).to_owned(), serde_json::json!([svg, color])))
        .collect();
    let families: Vec<_> = crate::model_names::FAMILIES
        .iter()
        .map(|(start, _, logo)| (start, logo))
        .collect();
    let data = |json: serde_json::Result<String>| json.unwrap_or_else(|_| "[]".into());
    BRAND_SCRIPT
        .replace("__LOGOS__", &data(serde_json::to_string(&logos)))
        .replace("__FAMILIES__", &data(serde_json::to_string(&families)))
        .replace(
            "__SERVICES__",
            &data(serde_json::to_string(crate::ai_logos::SERVICES)),
        )
        .replace("__NAME__", &json(&display_name()))
        .replace("__PRODUCT__", &json(haskone_brand::PRODUCT_NAME))
        .replace("__AI__", &json(haskone_brand::AI_NAME))
        .replace("__LOGO__", &json(haskone_brand::LOGO_SVG))
        .replace("__SHARE_PORT__", &crate::ports::SHARE.to_string())
        .replace("__GUIDE__", &json(&guide()))
        .replace("__FREE_THEN_PAID__", &list(crate::ai_costs::FREE_THEN_PAID))
        .replace("__PAID_ONLY__", &list(crate::ai_costs::PAID_ONLY))
}

/// The guide to this part of the product on its website, empty without one.
fn guide() -> String {
    haskone_brand::HOMEPAGE.map_or_else(String::new, |home| {
        format!("{}/docs/guide/ai/", home.trim_end_matches('/'))
    })
}

/// What the key for apps starts with: `sk-`, which the router's log hides
/// like its own prefix, then the product.
pub fn key_prefix() -> String {
    format!("sk-{}-", haskone_brand::stem!())
}

/// The model list and what gives it to the server (`models.mjs`), written
/// beside the launcher under these names.
const MODELS_SCRIPT: &str = "models.mjs";
const MODELS_LIST: &str = "models.json";

/// The files the launcher in `folder` reads: haskone's own model list, in
/// place of the one the server would fetch from its maker's service.
pub fn launcher_files(folder: &Path) -> [(PathBuf, &'static str); 2] {
    [
        (
            folder.join(MODELS_SCRIPT),
            include_str!("freellmapi/models.mjs"),
        ),
        (
            folder.join(MODELS_LIST),
            include_str!("freellmapi/models.json"),
        ),
    ]
}

/// How the router names itself to a service that asks (AI Horde).
fn agent() -> String {
    let site = haskone_brand::HOMEPAGE.unwrap_or_default();
    format!(
        "{}:1:{}",
        haskone_brand::PRODUCT_NAME,
        site.trim_start_matches("https://")
    )
}

/// The launcher: imports the bundled server from the install's app archive
/// and starts it, serving the dashboard in `client` (the branded copy, or
/// the install's own when it could not be made). Electron reads `.asar`
/// paths as folders, also as Node.
///
/// The server makes the key apps use with its own name in front. A trigger
/// that lasts as long as the connection puts the product's there, on each
/// new key; one made before stays as it is, since tools are set up with it.
/// Without it (a later version may keep the key elsewhere) the server runs
/// with the key it made.
///
/// The server's pages may only call the server itself. The dashboard's
/// Routing page also asks the sharing gateway, so its address on this
/// computer is added to that rule, and nothing else.
pub fn launcher(home: &Path, data: &Path, client: &Path, port: u16) -> String {
    let resources = home.join("resources");
    let server = resources.join("app.asar").join("build").join("server.mjs");
    let database = data.join("freeapi.db");
    // JSON strings are valid JavaScript strings, backslashes and all.
    let text = |path: &Path| serde_json::to_string(&path.to_string_lossy()).unwrap_or_default();
    format!(
        "// Written by the dev stack on every start: runs the AI router's bundled server\n\
         // without its tray app. Changes here are overwritten.\n\
         import {{ pathToFileURL }} from \"node:url\";\n\
         import {{ existsSync, mkdirSync, readFileSync }} from \"node:fs\";\n\
         import {{ dirname }} from \"node:path\";\n\
         import {{ ServerResponse }} from \"node:http\";\n\
         const setHeader = ServerResponse.prototype.setHeader;\n\
         ServerResponse.prototype.setHeader = function (name, value) {{\n\
         \x20 const rule = String(name).toLowerCase() === \"content-security-policy\" && typeof value === \"string\";\n\
         \x20 return setHeader.call(this, name, rule ? value.replace(\"connect-src 'self'\", \"connect-src 'self' http://127.0.0.1:{share}\") : value);\n\
         }};\n\
         const {{ install }} = await import(new URL(\"./{MODELS_SCRIPT}\", import.meta.url).href);\n\
         let opened = null;\n\
         install({{\n\
         \x20 list: JSON.parse(readFileSync(new URL(\"./{MODELS_LIST}\", import.meta.url), \"utf8\")),\n\
         \x20 agent: {agent},\n\
         \x20 platforms: () => opened().prepare(\"SELECT DISTINCT platform FROM api_keys WHERE enabled = 1\").all().map((row) => row.platform),\n\
         }});\n\
         const database = {database};\n\
         const first = !existsSync(database);\n\
         mkdirSync(dirname(database), {{ recursive: true }});\n\
         const {{ startServer, getDb }} = await import(pathToFileURL({server}).href);\n\
         opened = getDb;\n\
         const {{ port }} = await startServer({{ dbPath: database, clientDist: {client}, host: \"127.0.0.1\", preferredPort: {port} }});\n\
         if (port !== {port}) {{\n\
         \x20 console.error(`[haskone] port {port} was taken; the AI router chose ${{port}}. Stopping.`);\n\
         \x20 process.exit(1);\n\
         }}\n\
         try {{\n\
         \x20 const db = getDb();\n\
         \x20 db.exec(`CREATE TEMP TRIGGER product_key AFTER UPDATE ON settings\n\
         \x20   WHEN NEW.key = 'unified_api_key' AND NEW.value LIKE 'freellmapi-%'\n\
         \x20   BEGIN UPDATE settings SET value = '{prefix}' || substr(NEW.value, 12) WHERE key = NEW.key; END`);\n\
         \x20 if (first) db.exec(\"UPDATE settings SET value = value WHERE key = 'unified_api_key'\");\n\
         }} catch {{\n\
         \x20 console.warn(\"[haskone] The key for apps keeps the server's own prefix.\");\n\
         }}\n\
         // A new install would turn on every provider that needs no key by itself,\n\
         // volunteers' computers included. That is the user's choice, under Keys.\n\
         try {{\n\
         \x20 getDb().exec(\"UPDATE settings SET value = 'done' WHERE key = 'keyless_defaults' AND value = 'pending'\");\n\
         }} catch {{\n\
         \x20 console.warn(\"[haskone] Providers without a key may have been turned on.\");\n\
         }}\n\
         console.log(`[haskone] The AI router listens on http://127.0.0.1:${{port}}`);\n",
        database = text(&database),
        server = text(&server),
        client = text(client),
        prefix = key_prefix(),
        agent = serde_json::to_string(&agent()).unwrap_or_default(),
        share = crate::ports::SHARE,
    )
}

/// The supervised program: the install's own executable as Node, on the
/// launcher, counted as started once its port answers.
pub fn program(home: &Path, launcher: &Path, port: u16, logs: &Path) -> Program {
    Program {
        name: PROGRAM.to_owned(),
        exe: home.join(EXE),
        args: vec![launcher.to_string_lossy().into_owned()],
        // The tray app and its updater never load: the catalog updates it.
        // Nor does the server look for updates or send the year's figures to
        // its maker's service for a video (its "Wrapped").
        env: [
            ("ELECTRON_RUN_AS_NODE", "1"),
            ("FREELLMAPI_UPDATE_CHECK", "off"),
            ("WRAPPED_ENABLED", "off"),
            (
                "PREMIUM_SITE_URL",
                haskone_brand::HOMEPAGE.unwrap_or_default(),
            ),
        ]
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .to_vec(),
        cwd: Some(home.to_path_buf()),
        log: logs.join(format!("{PROGRAM}.log")),
        ready_port: Some(port),
        stop: None,
        shell: None,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_PORT, Settings, brand_dashboard, brand_index, brand_script, display_name, launcher,
        program,
    };
    use std::path::Path;

    #[test]
    fn the_dashboard_page_carries_the_brand() {
        let html = "<html><head><title>FreeLLMAPI · Unified LLM Router</title>\
                    <link rel=\"stylesheet\" href=\"/assets/index.css\"></head><body></body></html>";
        let page = brand_index(html);
        assert!(page.contains(&format!("<title>{}</title>", display_name())));
        assert!(!page.contains("FreeLLMAPI"));
        // The branding loads after the dashboard's own styles.
        let own = page.find("/assets/index.css").unwrap();
        assert!(own < page.find("/haskone-brand.css").unwrap());
        assert!(page.contains("<script src=\"/haskone-brand.js\"></script>"));
        let script = brand_script();
        for left in [
            "__NAME__",
            "__LOGO__",
            "__SHARE_PORT__",
            "__GUIDE__",
            "__FREE_THEN_PAID__",
            "__PAID_ONLY__",
            "__LOGOS__",
            "__FAMILIES__",
            "__SERVICES__",
        ] {
            assert!(!script.contains(left), "{left}");
        }
        assert!(script.contains(&serde_json::to_string(&display_name()).unwrap()));
    }

    #[test]
    fn the_branded_copy_leaves_the_install_alone() {
        let root = std::env::temp_dir().join(format!("yk-brand-{}", std::process::id()));
        let home = root.join("home");
        let client = home.join("resources").join("client-dist");
        std::fs::create_dir_all(client.join("assets")).unwrap();
        let page = "<html><head><title>FreeLLMAPI</title></head></html>";
        std::fs::write(client.join("index.html"), page).unwrap();
        std::fs::write(client.join("assets").join("app.js"), "x").unwrap();
        let dest = root.join("etc").join("client");
        brand_dashboard(&home, &dest).unwrap();
        // Twice: the second keeps the copy and writes the branding again.
        brand_dashboard(&home, &dest).unwrap();
        assert!(dest.join("assets").join("app.js").is_file());
        assert!(dest.join("haskone-brand.js").is_file());
        let branded = std::fs::read_to_string(dest.join("index.html")).unwrap();
        assert!(branded.contains("/haskone-brand.css"));
        assert_eq!(
            std::fs::read_to_string(client.join("index.html")).unwrap(),
            page
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_model_list_has_what_the_router_checks() {
        let [(_, script), (_, list)] = super::launcher_files(Path::new("etc"));
        assert!(script.contains("BLOCKED.test(url.hostname)"));
        let list: serde_json::Value = serde_json::from_str(list).unwrap();
        assert!(list["version"].as_str().unwrap() > "2026.06.07");
        assert_eq!(list["tier"], "monthly");
        let models = list["models"].as_array().unwrap();
        assert!(models.len() > 400);
        assert!(models.iter().all(|m| {
            m["platform"].is_string() && m["modelId"].is_string() && m["limits"].is_object()
        }));
    }

    #[test]
    fn settings_default_to_on_at_the_desktop_port() {
        let settings: Settings = toml::from_str("").unwrap();
        assert!(settings.enabled);
        assert_eq!(settings.port, DEFAULT_PORT);
        assert!(toml::from_str::<Settings>("colour = 1").is_err());
    }

    #[test]
    fn the_launcher_starts_the_bundled_server_on_loopback() {
        let home = Path::new(r"D:\Stack\bin\freellmapi\freellmapi-0.16.84");
        let text = launcher(
            home,
            Path::new(r"D:\Stack\data\freellmapi"),
            Path::new(r"D:\Stack\etc\freellmapi\client"),
            31500,
        );
        assert!(text.contains(r#"clientDist: "D:\\Stack\\etc\\freellmapi\\client""#));
        assert!(text.contains(r#""D:\\Stack\\bin\\freellmapi\\freellmapi-0.16.84\\resources\\app.asar\\build\\server.mjs""#));
        assert!(text.contains(r#""D:\\Stack\\data\\freellmapi\\freeapi.db""#));
        assert!(text.contains("host: \"127.0.0.1\", preferredPort: 31500"));
        assert!(text.contains("if (port !== 31500)"));
        // The dashboard may ask the sharing gateway, and only it.
        assert!(text.contains(&format!(
            "connect-src 'self' http://127.0.0.1:{}\"",
            crate::ports::SHARE
        )));
        // The model list is haskone's own, handed over before the server loads.
        let given = text.find("install({").unwrap();
        assert!(given < text.find("server.mjs").unwrap());
        for (file, content) in super::launcher_files(Path::new("etc")) {
            assert!(text.contains(file.file_name().unwrap().to_str().unwrap()));
            assert!(!content.is_empty());
        }
        // New keys carry the product's name; `freellmapi-` is 11 long.
        assert!(text.contains(&format!(
            "'{}' || substr(NEW.value, 12)",
            super::key_prefix()
        )));
        let p = program(
            home,
            Path::new(r"D:\Stack\etc\freellmapi\run.mjs"),
            31500,
            Path::new(r"D:\Stack\logs"),
        );
        assert_eq!(p.exe, home.join("FreeLLMAPI.exe"));
        assert!(
            p.env
                .contains(&("ELECTRON_RUN_AS_NODE".to_owned(), "1".to_owned()))
        );
        assert_eq!(p.ready_port, Some(31500));
        assert_eq!(p.args, [r"D:\Stack\etc\freellmapi\run.mjs"]);
    }
}
