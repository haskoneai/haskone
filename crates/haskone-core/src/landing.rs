//! The page `http://localhost/` shows while `www/` has no index of its own:
//! every project with its addresses, the tools, and what the stack runs.
//!
//! It is plain HTML, written on every start to `etc/landing/index.html`, so
//! it works without PHP and needs nothing from the network. The web servers
//! serve the folder at [`PATH`] and fall back to it only for `/` itself;
//! `http://localhost/<folder>/` keeps showing that folder.
//!
//! It looks like the app's Localhost page: the colors, type, corner radius
//! and motion come from `resources/theme.json`, and the logos are the app's
//! own. Its tiles, curves and server rows are live: the running stack writes
//! `status.json` beside the page every 2 seconds (`haskone-dev start`), and
//! the page's script reads it.

use std::fmt::Write as _;
use std::path::Path;

use crate::sites::address;

/// Where the web servers serve the landing folder.
pub const PATH: &str = "/_haskone/";

/// One project on the page.
pub struct Project {
    pub name: String,
    /// The logo name [`crate::frameworks::detect`] gives, if any.
    pub kind: Option<&'static str>,
    pub folder: String,
}

/// Everything the page shows.
pub struct Landing<'a> {
    pub http: u16,
    pub https: Option<u16>,
    /// Server name and version, in start order: ("Apache", "2.4.66").
    pub servers: Vec<(String, String)>,
    pub projects: &'a [Project],
    /// Tools with a page of their own: (name, project name serving it).
    pub tools: Vec<(&'static str, String)>,
    pub www: &'a Path,
    /// The database's logo name (`mariadb` or `mysql`), for its server row.
    pub database: &'static str,
    /// The sites' local domain besides `.localhost` (`test` by default).
    pub domain: &'a str,
}

/// A brand mark: the label shown for it, its Simple Icons drawing, and its
/// color on the light and on the dark theme. The dark one keeps the brand's
/// hue but is lighter where the brand color would vanish on a dark card,
/// as the app's logos do.
struct Mark {
    label: &'static str,
    svg: &'static str,
    light: &'static str,
    dark: &'static str,
}

macro_rules! logo {
    ($file:literal) => {
        include_str!(concat!("../../../resources/logos/", $file, ".svg"))
    };
}

fn mark(name: &str) -> Option<Mark> {
    let (label, svg, light, dark) = match name {
        "laravel" => ("Laravel", logo!("laravel"), "#FF2D20", "#FF5A4F"),
        "wordpress" => ("WordPress", logo!("wordpress"), "#21759B", "#4A9FD0"),
        "symfony" => ("Symfony", logo!("symfony"), "#000000", "#E6E6E6"),
        "drupal" => ("Drupal", logo!("drupal"), "#0678BE", "#3A9CE0"),
        "codeigniter" => ("CodeIgniter", logo!("codeigniter"), "#EF4223", "#F4654B"),
        "nodedotjs" => ("Node.js", logo!("nodedotjs"), "#5FA04E", "#73BF60"),
        "nextdotjs" => ("Next.js", logo!("nextdotjs"), "#000000", "#E6E6E6"),
        "nuxt" => ("Nuxt", logo!("nuxt"), "#00A866", "#00DC82"),
        "vite" => ("Vite", logo!("vite"), "#9135FF", "#A66BFF"),
        "astro" => ("Astro", logo!("astro"), "#BC52EE", "#CC7AF2"),
        "python" => ("Python", logo!("python"), "#3776AB", "#5C9AD6"),
        "phpmyadmin" => ("phpMyAdmin", logo!("phpmyadmin"), "#6C78AF", "#8C97CC"),
        "php" => ("PHP", logo!("php"), "#777BB4", "#8F93C8"),
        "html5" => ("HTML", logo!("html5"), "#E34F26", "#EF6A45"),
        "apache" => ("Apache", logo!("apache"), "#7C297D", "#C065C1"),
        "nginx" => ("Nginx", logo!("nginx"), "#009639", "#1FBF57"),
        "mariadb" => ("MariaDB", logo!("mariadb"), "#003545", "#4FA3B8"),
        "mysql" => ("MySQL", logo!("mysql"), "#4479A1", "#6A9FC8"),
        "composer" => ("Composer", logo!("composer"), "#885630", "#C08455"),
        "ollama" => ("Ollama", logo!("ollama"), "#000000", "#E6E6E6"),
        "lmstudio" => ("LM Studio", logo!("lmstudio"), "#000000", "#E6E6E6"),
        _ => return None,
    };
    Some(Mark {
        label,
        svg,
        light,
        dark,
    })
}

/// The mark as inline SVG in a tinted tile, or the first letter of `name`
/// when there is no mark.
fn tile(kind: &str, name: &str, class: &str) -> String {
    match mark(kind) {
        Some(m) => {
            // The drawing paints with currentColor; the tile sets it per theme.
            let svg = m.svg.replacen("<svg ", "<svg aria-hidden=\"true\" ", 1);
            let svg = svg
                .find("<title>")
                .zip(svg.find("</title>"))
                .map_or(svg.clone(), |(a, b)| {
                    format!("{}{}", &svg[..a], &svg[b + 8..])
                });
            format!(
                "<span class=\"{class}\" style=\"--c:{};--cd:{}\">{svg}</span>",
                m.light, m.dark
            )
        }
        None => format!(
            "<span class=\"{class} letter\">{}</span>",
            escape(&initial(name))
        ),
    }
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// The first letter of a project, for a tile without a logo.
fn initial(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map_or('?', |c| c.to_ascii_uppercase())
        .to_string()
}

/// An address without the final slash, for showing.
fn shown(url: &str) -> String {
    escape(url.trim_end_matches('/'))
}

/// The outline icons of the tabs and buttons, as the app draws them.
fn glyph(name: &str) -> String {
    let paths = match name {
        "overview" => {
            r#"<rect x="3" y="4" width="18" height="7" rx="2"/><rect x="3" y="13" width="18" height="7" rx="2"/><path d="M7 7.5h.01M7 16.5h.01"/>"#
        }
        "projects" => r#"<path d="m16 18 6-6-6-6M8 6l-6 6 6 6"/>"#,
        "servers" => r#"<path d="m12 2 10 5-10 5L2 7zM2 12l10 5 10-5M2 17l10 5 10-5"/>"#,
        "ai" => {
            r#"<path d="m12 3 1.9 5.8a2 2 0 0 0 1.3 1.3L21 12l-5.8 1.9a2 2 0 0 0-1.3 1.3L12 21l-1.9-5.8a2 2 0 0 0-1.3-1.3L3 12l5.8-1.9a2 2 0 0 0 1.3-1.3zM19 3v4M21 5h-4"/>"#
        }
        "tools" => {
            r#"<ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 5v14c0 1.7 4 3 9 3s9-1.3 9-3V5M3 12c0 1.7 4 3 9 3s9-1.3 9-3"/>"#
        }
        "copy" => {
            r#"<rect x="8" y="8" width="14" height="14" rx="2"/><path d="M4 16a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2"/>"#
        }
        _ => {
            r#"<path d="M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>"#
        }
    };
    format!(r#"<svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">{paths}</svg>"#)
}

/// The logos the live server rows use, by program, as JSON for the script.
/// `</` is escaped so that no text closes the script element early.
fn logos_json(database: &str) -> String {
    let mut map = serde_json::Map::new();
    for name in ["apache", "nginx", "php", "nodedotjs", "ollama", "lmstudio"] {
        map.insert(name.into(), tile(name, name, "logo").into());
    }
    map.insert("database".into(), tile(database, "database", "logo").into());
    // The AI router (FreeLLMAPI) carries the product's own logo.
    let brand = format!("<span class=\"logo brand-logo\">{}</span>", brand_mark());
    map.insert("freellmapi".into(), brand.clone().into());
    map.insert(crate::freellmapi::PROGRAM.into(), brand.into());
    map.insert(
        "server".into(),
        format!("<span class=\"logo plain\">{}</span>", glyph("overview")).into(),
    );
    for name in ["copy", "open"] {
        map.insert(name.into(), glyph(name).into());
    }
    serde_json::Value::Object(map)
        .to_string()
        .replace("</", "<\\/")
}

/// What each server program is called and its version, as JSON for the
/// script: `{"apache":["Apache HTTP Server","2.4.66"]}`.
fn names_json(l: &Landing) -> String {
    let mut map = serde_json::Map::new();
    let mut add = |program: &str, name: &str, version: &str| {
        map.entry(program)
            .or_insert_with(|| serde_json::json!([name, version]));
    };
    for (name, version) in &l.servers {
        match name.as_str() {
            "Apache" => add("apache", "Apache HTTP Server", version),
            "Nginx" => add("nginx", name, version),
            "PHP" => add("php", name, version),
            _ => add("database", name, version),
        }
    }
    let router = crate::catalog::ai_router_name();
    add(crate::freellmapi::PROGRAM, &router, "");
    serde_json::Value::Object(map)
        .to_string()
        .replace("</", "<\\/")
}

/// One of the Overview's tiles; the script fills in `k-<id>`. `curve`: the
/// class of the curve beside the figure.
fn figure(id: &str, name: &str, at: usize, curve: Option<&str>) -> String {
    let curve = curve.map_or_else(String::new, |class| {
        format!(
            r#"<svg class="curve {class}" id="c-{id}" viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true"><path class="area"/><path class="line"/></svg>"#
        )
    });
    format!(
        r#"<div class="card tile" style="--i:{at}"><div class="fig"><span class="label">{name}</span><b class="value" id="k-{id}">—</b><small id="k-{id}-sub">&nbsp;</small></div>{curve}</div>"#
    )
}

/// Marks the page this build writes. `status.json` carries it too, so a page
/// left open in a browser loads the new one after an update.
pub fn edition() -> String {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::hash::DefaultHasher::new();
    (SCRIPT, STYLE, env!("CARGO_PKG_VERSION")).hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// The page as HTML.
pub fn page(l: &Landing) -> String {
    let mut out = head();
    let localhost = address("http", "localhost", l.http);
    let www = escape(&l.www.display().to_string());
    let product = escape(haskone_brand::PRODUCT_NAME);

    // Title bar: the brand, the sections and the theme button.
    let mut sections = vec![
        ("overview", "Overview"),
        ("projects", "Builds"),
        ("servers", "Servers"),
        ("ai", "Intelligence"),
    ];
    if !l.tools.is_empty() {
        sections.push(("tools", "Tools"));
    }
    let mut tabs = String::new();
    for (at, (id, name)) in sections.into_iter().enumerate() {
        let on = if at == 0 { " class=\"on\"" } else { "" };
        let icon = glyph(id);
        let _ = write!(
            tabs,
            r##"<a href="#{id}"{on} title="{name}">{icon}<span>{name}</span></a>"##
        );
    }
    let _ = writeln!(
        out,
        r#"<header class="top"><div class="top-inner"><div class="brand">{}<b>{product}</b><small>Localhost</small></div><nav class="tabs" aria-label="Sections">{tabs}</nav>{THEME_SWITCH}</div></header>
<main>"#,
        brand_mark()
    );

    // Overview: how the server stands, then the app's tiles.
    let tiles = [
        figure("servers", "Servers", 1, None),
        figure("cpu", "CPU", 2, Some("cpu")),
        figure("mem", "Memory", 3, Some("mem")),
        figure("requests", "Requests today", 4, Some("req")),
        figure("projects", "Builds", 5, None),
        figure("domain", "Local domain", 6, None),
        figure("databases", "Databases", 7, None),
        figure("disk", "Disk space", 8, None),
    ];
    let _ = writeln!(
        out,
        r#"<section id="overview"><p class="greet" id="greet">Hello</p><div class="status"><i class="dot busy" id="dot"></i><h1 id="state">Starting</h1><span id="state-note">{}</span></div><div class="tiles">{}</div></section>"#,
        shown(&localhost),
        tiles.concat()
    );

    let mut index = tiles.len();
    let mut stagger = || {
        index += 1;
        index.min(20)
    };

    let count = l.projects.len();
    // The names the page shows, which it compares with the live status's
    // `projects` to reload when a folder comes or goes ("/" cannot be in a
    // folder name).
    let names: Vec<&str> = l.projects.iter().map(|p| p.name.as_str()).collect();
    let _ = write!(
        out,
        r#"<section id="projects" data-edition="{}" data-names="{}" data-domain="{}"><div class="bar"><h2>Builds<span class="count">{count}</span></h2><span class="path" title="{www}">Builds folder: {www}</span>"#,
        edition(),
        escape(&names.join("/")),
        escape(l.domain)
    );
    if count > 6 {
        out.push_str(
            "<label class=\"search\"><svg viewBox=\"0 0 16 16\" aria-hidden=\"true\"><circle cx=\"6.5\" cy=\"6.5\" r=\"4.5\"/>\
             <path d=\"M10 10l4 4\"/></svg><input id=\"filter\" type=\"search\" placeholder=\"Filter builds\" \
             autocomplete=\"off\" aria-label=\"Filter builds\"></label>",
        );
    }
    out.push_str("</div>");
    if l.projects.is_empty() {
        let _ = write!(
            out,
            "<div class=\"card empty\" style=\"--i:{}\"><b>No builds yet</b><p>Each folder in the builds folder becomes a build, \
             served at <code>http://&lt;folder&gt;.localhost</code>.</p></div>",
            stagger(),
        );
    } else {
        out.push_str("<div class=\"grid\">");
        for project in l.projects {
            let main = address("http", &format!("{}.localhost", project.name), l.http);
            // The script puts one of these first once the name works.
            let named = format!("{}.{}", project.name, l.domain);
            let plain = address("http", &named, l.http);
            let secure = l.https.map(|port| address("https", &named, port));
            let kind = project.kind.unwrap_or_default();
            let label = mark(kind).map_or("", |m| m.label);
            let name = escape(&project.name);
            let _ = write!(
                out,
                r#"<article class="card" style="--i:{}" data-name="{name}" data-http="{}" data-https="{}" title="{}"><a class="open" href="{}"{NEW_TAB}>{}<span class="text"><b>{name}</b><small>{}</small></span></a><span class="kind">{label}</span><div class="links"><a class="other" href="{}"{NEW_TAB} title="Works without any setup" hidden>{name}.localhost</a><a href="{}"{NEW_TAB} title="The same folder under localhost">localhost/{name}</a></div></article>"#,
                stagger(),
                escape(&plain),
                escape(secure.as_deref().unwrap_or(&plain)),
                escape(&project.folder),
                escape(&main),
                tile(kind, &project.name, "logo"),
                shown(&main),
                escape(&main),
                escape(&format!("{localhost}{}/", project.name)),
            );
        }
        out.push_str("</div><p class=\"nomatch empty\" hidden>No build matches.</p>");
    }
    out.push_str("</section>\n");

    // The servers and the AI gateways: filled in by the script.
    let _ = writeln!(
        out,
        r#"<section id="servers"><h2>Servers</h2><div class="card table" id="server-list"><div class="thead"><span>Name</span><span>Status</span><span>Details</span><span></span><span>CPU</span><span>Memory</span></div><div class="none">Reading the servers' figures…</div></div></section>
<section id="ai"><h2>Intelligence</h2><div class="card table" id="ai-list" data-router="{}" data-product="{product}"><div class="none">Looking for AI on this computer…</div></div><div class="card use" id="ai-use" hidden></div></section>"#,
        escape(&crate::catalog::ai_router_name())
    );

    if !l.tools.is_empty() {
        out.push_str("<section id=\"tools\"><h2>Tools</h2><div class=\"tools\">");
        for (name, site) in &l.tools {
            let href = address("http", &format!("{site}.localhost"), l.http);
            let _ = write!(
                out,
                r#"<a class="card tool" style="--i:{}" href="{}"{NEW_TAB}>{}<span class="text"><b>{}</b><small>{}</small></span>{}</a>"#,
                stagger(),
                escape(&href),
                tile(site, name, "logo"),
                escape(name),
                shown(&href),
                glyph("open")
            );
        }
        out.push_str("</div></section>\n");
    }
    out.push_str("</main>\n");
    let _ = writeln!(
        out,
        "<footer><p>An <code>index.php</code> or <code>index.html</code> in the projects folder \
         takes the place of this page.</p>{}</footer>",
        brand_footer()
    );
    let _ = write!(
        out,
        "<script id=\"logos\" type=\"application/json\">{}</script>\n\
         <script id=\"names\" type=\"application/json\">{}</script>\n\
         <script>\n{SCRIPT}</script>\n</body>\n</html>\n",
        logos_json(l.database),
        names_json(l)
    );
    out
}

/// The document head: the brand's name and logo, the theme picked before
/// the first paint, and the styles; no file or font from the network.
fn head() -> String {
    let product = escape(haskone_brand::PRODUCT_NAME);
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n\
         <meta name=\"color-scheme\" content=\"light dark\">\n<meta name=\"generator\" content=\"{product}\">\n\
         <title>Localhost · {product}</title>\n<link rel=\"icon\" href=\"{}\">\n\
         <script>\n{THEME}</script>\n<style>\n{STYLE}{}</style>\n<body>\n",
        favicon(),
        brand_accent()
    )
}

const STYLE: &str = include_str!("landing/page.css");

/// The brand's accent (its theme's, else the product theme's) over the
/// stylesheet's own, so the page follows a rebrand without editing it.
pub(crate) fn brand_accent() -> String {
    format!(
        ":root{{--accent:{}}}\n:root[data-theme=dark]{{--accent:{}}}\n",
        haskone_brand::ACCENT_LIGHT,
        haskone_brand::ACCENT_DARK
    )
}

/// Links to projects, tools and sites open in a tab of their own, so the
/// landing page stays open; the section tabs stay in the page.
const NEW_TAB: &str = " target=\"_blank\" rel=\"noopener\"";

/// Sets `data-theme` on `<html>` before anything is drawn: the pick saved in
/// the browser, else the system's, which it follows while the page is open.
const THEME: &str = include_str!("landing/theme.js");

/// The title bar's theme button: one icon for the current pick (System,
/// Light or Dark); a click moves to the next (page.js wires it).
const THEME_SWITCH: &str = "<button type=\"button\" class=\"theme\" aria-label=\"Theme\">\
<svg class=\"t-system\" viewBox=\"0 0 16 16\"><rect x=\"2\" y=\"3\" width=\"12\" height=\"8\" rx=\"1.5\"/><path d=\"M6 14h4M8 11v3\"/></svg>\
<svg class=\"t-light\" viewBox=\"0 0 16 16\"><circle cx=\"8\" cy=\"8\" r=\"3\"/><path d=\"M8 1.5v1.5M8 13v1.5M1.5 8H3M13 8h1.5M3.4 3.4l1 1M11.6 11.6l1 1M3.4 12.6l1-1M11.6 4.4l1-1\"/></svg>\
<svg class=\"t-dark\" viewBox=\"0 0 16 16\"><path d=\"M13.5 9.5A5.5 5.5 0 0 1 6.5 2.5a5.5 5.5 0 1 0 7 7z\"/></svg></button>";

/// The brand's logo for the title bar: decorative, since its name follows,
/// so its own title and label go.
fn brand_mark() -> String {
    let mut svg = haskone_brand::LOGO_SVG.trim().to_owned();
    if let (Some(start), Some(end)) = (svg.find("<title"), svg.find("</title>")) {
        svg.replace_range(start..end + "</title>".len(), "");
    }
    if let Some(start) = svg.find(" aria-labelledby=\"")
        && let Some(len) = svg[start + 18..].find('"')
    {
        svg.replace_range(start..start + 18 + len + 1, "");
    }
    svg.replacen(
        "<svg",
        "<svg class=\"mark\" aria-hidden=\"true\" focusable=\"false\"",
        1,
    )
}

/// The brand's logo as the tab icon, a `data:` address.
fn favicon() -> String {
    let mut out = String::from("data:image/svg+xml,");
    for c in haskone_brand::LOGO_SVG.trim().chars() {
        match c {
            '%' => out.push_str("%25"),
            '#' => out.push_str("%23"),
            '<' => out.push_str("%3C"),
            '>' => out.push_str("%3E"),
            '"' => out.push_str("%22"),
            '&' => out.push_str("%26"),
            '\r' | '\n' | '\t' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// The footer's brand line: tagline, then the brand's own site by its
/// domain and its source, where it has them (the app's About page names the
/// project it is built on).
fn brand_footer() -> String {
    use haskone_brand::{HOMEPAGE, PRODUCT_NAME, REPOSITORY, TAGLINE};
    let mut links = Vec::new();
    if let Some(url) = HOMEPAGE {
        links.push(format!(
            "<a href=\"{}\"{NEW_TAB}>{}</a>",
            escape(url),
            escape(domain(url))
        ));
    }
    if let Some(url) = REPOSITORY {
        links.push(format!("<a href=\"{}\"{NEW_TAB}>Source</a>", escape(url)));
    }
    format!(
        "<p class=\"made\">{}<span><b>{}</b> {}</span><span class=\"links-line\">{}</span></p>",
        brand_mark(),
        escape(PRODUCT_NAME),
        escape(TAGLINE),
        links.join(" · ")
    )
}

/// A site's address as people say it: `https://www.example.com/` gives
/// `example.com`.
fn domain(url: &str) -> &str {
    let host = url.split_once("://").map_or(url, |(_, rest)| rest);
    let host = host.split(['/', '?', '#']).next().unwrap_or(host);
    host.strip_prefix("www.").unwrap_or(host)
}

/// The live figures, tabs and filter.
const SCRIPT: &str = include_str!("landing/page.js");

#[cfg(test)]
mod tests {
    use super::*;

    fn landing<'a>(projects: &'a [Project], https: Option<u16>) -> Landing<'a> {
        Landing {
            http: 8080,
            https,
            servers: vec![("Apache".into(), "2.4.66".into())],
            projects,
            tools: vec![("phpMyAdmin", "phpmyadmin".into())],
            www: Path::new(r"D:\Stack\www"),
            database: "mariadb",
            domain: "test",
        }
    }

    #[test]
    fn has_the_live_parts_and_a_safe_logo_table() {
        let html = page(&landing(&[], None));
        for id in [
            "k-servers",
            "k-cpu",
            "c-cpu",
            "k-mem",
            "c-mem",
            "k-requests",
            "k-databases",
            "k-disk",
            "k-domain",
            "server-list",
            "state",
        ] {
            assert!(html.contains(&format!("id=\"{id}\"")), "{id}");
        }
        assert!(html.contains("/_haskone/status.json"));
        assert!(html.contains("href=\"#tools\""));
        let start = html.find("<script id=\"logos\"").unwrap();
        let table = &html[start..];
        let end = table.find("</script>").unwrap();
        let json = &table[table.find('>').unwrap() + 1..end];
        let parsed: serde_json::Value = serde_json::from_str(json).unwrap();
        assert!(parsed["database"].as_str().unwrap().contains("<svg"));
        // The servers go by their names, not their programs'.
        assert!(html.contains(r#""apache":["Apache HTTP Server","2.4.66"]"#));
    }

    /// Writes the page with made-up projects to the folder in
    /// `HASKONE_LANDING_PREVIEW`, to look at in a browser.
    #[test]
    #[ignore = "writes a preview page"]
    fn writes_a_preview() {
        let folder = std::env::var("HASKONE_LANDING_PREVIEW").unwrap();
        let project = |name: &str, kind| Project {
            name: name.into(),
            kind,
            folder: format!(r"D:\Stack\www\{name}"),
        };
        let projects = [
            project("api", Some("laravel")),
            project("blog", Some("wordpress")),
            project("notes", None),
            project("shop", Some("nextdotjs")),
        ];
        let mut shown = landing(&projects, Some(8443));
        shown.servers.push(("PHP".into(), "8.3.38".into()));
        shown.servers.push(("MariaDB".into(), "12.3.4".into()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(Path::new(&folder).join("index.html"), page(&shown)).unwrap();
    }

    #[test]
    fn carries_the_brand_and_the_theme_switch() {
        let html = page(&landing(&[], None));
        // The theme is set in the head, before the styles and the body.
        let theme = html.find("haskone-landing-theme").unwrap();
        assert!(theme < html.find("<style>").unwrap());
        for pick in ["system", "light", "dark"] {
            assert!(html.contains(&format!("class=\"t-{pick}\"")), "{pick}");
        }
        // The projects folder is named once.
        assert_eq!(html.matches("Builds folder:").count(), 1);
        // The brand's logo, decorative in the page and whole in the tab icon.
        let mark = brand_mark();
        assert!(mark.starts_with("<svg class=\"mark\" aria-hidden=\"true\""));
        assert!(!mark.contains("<title") && !mark.contains("aria-labelledby"));
        assert!(html.contains(&mark));
        let icon = favicon();
        assert!(icon.starts_with("data:image/svg+xml,%3Csvg"));
        assert!(!icon.contains(['"', '<', '>', '#', '\n']));
        assert!(html.contains(&format!(
            "<title>Localhost · {}",
            escape(haskone_brand::PRODUCT_NAME)
        )));
        // The footer names the brand's own site, never the upstream project.
        assert!(!html.contains("Based on"));
        if let Some(url) = haskone_brand::HOMEPAGE {
            assert!(html.contains(&format!(">{}</a>", escape(domain(url)))));
        }
        // The names shown, for the page to reload when a folder comes or goes.
        let projects = ["shop", "blog"].map(|name| Project {
            name: name.into(),
            kind: None,
            folder: format!(r"D:\Stack\www\{name}"),
        });
        let shop = page(&landing(&projects, None));
        assert!(shop.contains("data-names=\"shop/blog\""));
    }

    #[test]
    fn names_a_site_by_its_domain() {
        assert_eq!(domain("https://www.haskone.example/"), "haskone.example");
        assert_eq!(
            domain("https://contoso.example/start?x=1"),
            "contoso.example"
        );
        assert_eq!(domain("contoso.example"), "contoso.example");
    }

    #[test]
    fn links_every_project_by_each_address() {
        let projects = [Project {
            name: "shop".into(),
            kind: Some("laravel"),
            folder: r"D:\Stack\www\shop".into(),
        }];
        let html = page(&landing(&projects, Some(8443)));
        assert!(
            html.contains(
                "href=\"http://shop.localhost:8080/\" target=\"_blank\" rel=\"noopener\""
            )
        );
        // The section tabs stay in the page.
        assert!(!html.contains("href=\"#overview\" target"));
        // The local domain's come first once the script knows they work.
        assert!(html.contains("data-https=\"https://shop.test:8443/\""));
        assert!(html.contains("data-http=\"http://shop.test:8080/\""));
        assert!(html.contains("href=\"http://localhost:8080/shop/\""));
        assert!(html.contains("href=\"http://phpmyadmin.localhost:8080/\""));
        assert!(html.contains("--c:#FF2D20"));
        assert!(!html.contains("id=\"filter\""));
    }

    #[test]
    fn embeds_logos_without_their_titles() {
        let projects = [Project {
            name: "blog".into(),
            kind: Some("wordpress"),
            folder: String::new(),
        }];
        let html = page(&landing(&projects, None));
        assert!(html.contains("<svg aria-hidden=\"true\" role=\"img\""));
        assert!(!html.contains("<title>WordPress</title>"));
        // A project without a known kind shows its first letter.
        let plain = [Project {
            name: "notes".into(),
            kind: None,
            folder: String::new(),
        }];
        assert!(page(&landing(&plain, None)).contains("letter\">N</span>"));
    }

    #[test]
    fn escapes_names_and_says_where_projects_go() {
        let projects = [Project {
            name: "a<b>&\"c".into(),
            kind: None,
            folder: String::new(),
        }];
        let html = page(&landing(&projects, None));
        assert!(!html.contains("a<b>"));
        assert!(html.contains("a&lt;b&gt;&amp;&quot;c"));
        let none = page(&landing(&[], None));
        assert!(none.contains("card empty"));
        assert!(none.contains(r"D:\Stack\www"));
    }

    #[test]
    fn many_projects_get_a_filter() {
        let projects: Vec<Project> = (0..7)
            .map(|i| Project {
                name: format!("p{i}"),
                kind: Some("html5"),
                folder: String::new(),
            })
            .collect();
        assert!(page(&landing(&projects, None)).contains("id=\"filter\""));
    }
}
