//! Kerfwell: premium finish checker.
//!
//! Premium is not decoration. It is a small set of scales, used
//! consistently: spacing on one rhythm, type on one scale, one radius
//! family, one shadow family, readable contrast, and every interactive
//! element answering hover, focus, press and disabled. This scanner
//! checks the parts of that which source code can prove. The rest —
//! whether the page actually looks finished — needs eyes and a
//! screenshot, which the SKILL.md workflow covers.
//!
//! Usage: kerfwell [--json] [--min N] <path>...
//! Exit: 0 clean (or below --min), 2 findings at/above --min, 1 usage/IO.

use std::collections::{BTreeSet, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

#[derive(Debug, Clone)]
struct Finding {
    file: String,
    rule: &'static str,
    detail: String,
}

fn is_scannable(p: &Path) -> bool {
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "css" | "scss" | "html" | "htm" | "tsx" | "jsx" | "ts" | "js" | "vue" | "svelte"
    )
}

fn collect(path: &Path, out: &mut Vec<PathBuf>, visited: &mut HashSet<PathBuf>) {
    if path.is_file() {
        if is_scannable(path) {
            out.push(path.to_path_buf());
        }
        return;
    }
    // Guard against symlink loops revisiting the same directory.
    if let Ok(canon) = fs::canonicalize(path) {
        if !visited.insert(canon) {
            return;
        }
    }
    if let Ok(entries) = fs::read_dir(path) {
        for e in entries.flatten() {
            let p = e.path();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if p.is_dir() && (name == "node_modules" || name == "target" || name.starts_with('.')) {
                continue;
            }
            collect(&p, out, visited);
        }
    }
}

/// True when the match at byte `i` starts a property name of its own,
/// not the tail of a longer one (`color` inside `background-color`,
/// `top` inside `border-top`, `margin` inside `margin-left`).
fn at_name_start(bytes: &[u8], i: usize) -> bool {
    i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'-' || bytes[i - 1] == b'_')
}

/// The declaration value after `prop:` at match end `start`, or None
/// when the property name is not followed by a colon (so a Tailwind
/// class like `gap-[13px]` is not read as a `gap` declaration).
fn declaration_value<'a>(lower: &'a str, start: usize) -> Option<&'a str> {
    let rest = &lower[start..];
    let rest = rest.trim_start_matches([' ', '\t']);
    let rest = rest.strip_prefix(':')?;
    let end = rest.find([';', '}']).unwrap_or(rest.len());
    Some(&rest[..end.min(300)])
}

/// Numbers directly followed by "px" in declarations of the given
/// properties, e.g. `padding: 13px`. Byte-based, so non-ASCII text
/// (comments, content strings) cannot break slicing.
fn px_values(src: &str, props: &[&str]) -> Vec<f64> {
    let lower = src.to_lowercase();
    let bytes = lower.as_bytes();
    let mut vals = Vec::new();
    for prop in props {
        let mut from = 0;
        while let Some(i) = lower[from..].find(prop) {
            let at = from + i;
            from = at + prop.len();
            if !at_name_start(bytes, at) {
                continue;
            }
            let Some(decl) = declaration_value(&lower, from) else {
                continue;
            };
            let d = decl.as_bytes();
            let mut j = 0;
            while j < d.len() {
                let starts_number = d[j].is_ascii_digit()
                    || (d[j] == b'.' && j + 1 < d.len() && d[j + 1].is_ascii_digit());
                if !starts_number {
                    j += 1;
                    continue;
                }
                let num_start = j;
                let mut seen_dot = false;
                while j < d.len() && (d[j].is_ascii_digit() || (d[j] == b'.' && !seen_dot)) {
                    if d[j] == b'.' {
                        seen_dot = true;
                    }
                    j += 1;
                }
                if decl[j..].starts_with("px")
                    && !d.get(j + 2).is_some_and(|c| c.is_ascii_alphanumeric())
                {
                    if let Ok(v) = decl[num_start..j].parse::<f64>() {
                        vals.push(v);
                    }
                }
            }
        }
    }
    vals
}

/// Tailwind arbitrary values like p-[13px], text-[15px], rounded-[7px].
/// A prefix glued to a longer class name (`p-[` inside `gap-[`) is not
/// counted twice; a leading `-` for negative utilities is allowed.
fn arbitrary_px(src: &str, prefixes: &[&str]) -> Vec<f64> {
    let bytes = src.as_bytes();
    let mut vals = Vec::new();
    for pre in prefixes {
        let mut from = 0;
        while let Some(i) = src[from..].find(pre) {
            let at = from + i;
            from = at + pre.len();
            if at > 0 && bytes[at - 1].is_ascii_alphanumeric() {
                continue;
            }
            let rest = &src[from..];
            if let Some(end) = rest.find("px]") {
                if end < 8 {
                    if let Ok(v) = rest[..end].parse::<f64>() {
                        vals.push(v);
                    }
                }
            }
        }
    }
    vals
}

fn distinct(vals: &[f64]) -> BTreeSet<String> {
    vals.iter().map(|v| format!("{v}")).collect()
}

fn luminance(r: u8, g: u8, b: u8) -> f64 {
    let f = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.03928 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
}

fn contrast(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let (la, lb) = (luminance(a.0, a.1, a.2), luminance(b.0, b.1, b.2));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// First hex colour declared for `prop` in this block. The property
/// must stand on its own, so `background-color` never answers for
/// `color`. 3/4/6/8-digit hex are accepted; alpha is ignored.
fn hex_after(src: &str, prop: &str) -> Option<(u8, u8, u8)> {
    let bytes = src.as_bytes();
    let mut from = 0;
    while let Some(i) = src[from..].find(prop) {
        let at = from + i;
        from = at + prop.len();
        if !at_name_start(bytes, at) {
            continue;
        }
        let Some(decl) = declaration_value(src, from) else {
            continue;
        };
        let h = decl.find('#')? + 1;
        let hex: String = decl[h..].chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        let pair = |s: &str| u8::from_str_radix(s, 16).ok();
        return match hex.len() {
            3 | 4 => {
                let v: Vec<u8> = hex[..3]
                    .chars()
                    .map(|c| pair(&format!("{c}{c}")))
                    .collect::<Option<_>>()?;
                Some((v[0], v[1], v[2]))
            }
            6 | 8 => Some((pair(&hex[0..2])?, pair(&hex[2..4])?, pair(&hex[4..6])?)),
            _ => None,
        };
    }
    None
}

const SPACING_PROPS: &[&str] = &[
    "padding", "padding-top", "padding-right", "padding-bottom", "padding-left",
    "padding-inline", "padding-inline-start", "padding-inline-end",
    "padding-block", "padding-block-start", "padding-block-end",
    "margin", "margin-top", "margin-right", "margin-bottom", "margin-left",
    "margin-inline", "margin-inline-start", "margin-inline-end",
    "margin-block", "margin-block-start", "margin-block-end",
    "gap", "row-gap", "column-gap",
    "top", "left", "right", "bottom", "inset",
    "inset-inline", "inset-inline-start", "inset-inline-end",
    "inset-block", "inset-block-start", "inset-block-end",
];

const SPACING_CLASSES: &[&str] = &[
    "p-[", "px-[", "py-[", "pt-[", "pb-[", "pl-[", "pr-[", "ps-[", "pe-[",
    "m-[", "mx-[", "my-[", "mt-[", "mb-[", "ml-[", "mr-[", "ms-[", "me-[",
    "gap-[", "gap-x-[", "gap-y-[",
    "inset-[", "inset-x-[", "inset-y-[", "top-[", "bottom-[", "left-[", "right-[",
];

const RADIUS_PROPS: &[&str] = &[
    "border-radius",
    "border-top-left-radius", "border-top-right-radius",
    "border-bottom-left-radius", "border-bottom-right-radius",
    "border-start-start-radius", "border-start-end-radius",
    "border-end-start-radius", "border-end-end-radius",
];

fn check(file: &str, src: &str, out: &mut Vec<Finding>) {
    let lower = src.to_lowercase();
    let mut push = |rule, detail: String| out.push(Finding { file: file.to_string(), rule, detail });

    // Spacing rhythm: values off a 4px grid read as accidents.
    let mut spacing = px_values(src, SPACING_PROPS);
    spacing.extend(arbitrary_px(src, SPACING_CLASSES));
    let off: Vec<f64> = spacing.iter().cloned().filter(|v| *v > 0.0 && (*v % 4.0).abs() > 0.01 && (*v % 4.0 - 4.0).abs() > 0.01).collect();
    if off.len() >= 3 {
        push("spacing-off-grid", format!("{} spacing values off the 4px grid (e.g. {}px) — pick one rhythm", off.len(), off[0]));
    }
    if distinct(&spacing).len() > 12 {
        push("spacing-sprawl", format!("{} distinct spacing values — a premium scale needs about 6-8 steps", distinct(&spacing).len()));
    }

    // Type scale.
    let mut sizes = px_values(src, &["font-size"]);
    sizes.extend(arbitrary_px(src, &["text-["]));
    if distinct(&sizes).len() > 7 {
        push("type-sprawl", format!("{} distinct font sizes — settle on one scale of about 5-6 steps", distinct(&sizes).len()));
    }
    let tiny: Vec<f64> = sizes.iter().cloned().filter(|v| *v > 0.0 && *v < 12.0).collect();
    if !tiny.is_empty() {
        push("type-too-small", format!("font-size {}px is below readable body size", tiny[0]));
    }

    // Radius and shadow families.
    let mut radii = px_values(src, RADIUS_PROPS);
    radii.extend(arbitrary_px(src, &[
        "rounded-[", "rounded-t-[", "rounded-b-[", "rounded-l-[", "rounded-r-[",
        "rounded-tl-[", "rounded-tr-[", "rounded-bl-[", "rounded-br-[",
        "rounded-s-[", "rounded-e-[", "rounded-ss-[", "rounded-se-[",
        "rounded-es-[", "rounded-ee-[",
    ]));
    if distinct(&radii).len() > 4 {
        push("radius-sprawl", format!("{} distinct radii — one family (control, card, pill) reads finished", distinct(&radii).len()));
    }
    let shadows = lower.matches("box-shadow").count() + lower.matches("shadow-[").count();
    let shadow_vals = px_values(src, &["box-shadow"]);
    let heavy = shadow_vals.iter().filter(|v| **v > 40.0).count();
    if heavy > 0 {
        push("shadow-heavy", format!("{heavy} shadow offsets/blurs over 40px — depth should be quiet, not fog"));
    }
    if shadows > 10 {
        push("shadow-sprawl", format!("{shadows} separate shadows — define 2-3 elevation levels and reuse them"));
    }

    // Contrast: colour pairs declared in the same rule.
    for block in lower.split('}') {
        let bg = hex_after(block, "background-color").or_else(|| hex_after(block, "background"));
        if let (Some(fg), Some(bg)) = (hex_after(block, "color"), bg) {
            let ratio = contrast(fg, bg);
            if ratio < 4.5 {
                push("contrast-low", format!("text/background contrast {ratio:.2}:1 is under the 4.5:1 reading floor"));
            }
        }
    }

    // Interaction states.
    let has_hover = lower.contains(":hover") || lower.contains("hover:");
    let has_focus = lower.contains(":focus") || lower.contains("focus:") || lower.contains("focus-visible");
    if has_hover && !has_focus {
        push("state-focus-missing", "hover styling with no focus style — keyboard users get no answer".into());
    }
    if lower.contains("outline: none") || lower.contains("outline:none") || lower.contains("outline : none") || lower.contains("outline :none") || lower.contains("outline-none") {
        // A plain :focus rule does not excuse it — that is often the
        // very rule removing the outline. A visible replacement
        // (focus-visible styling) does.
        if !lower.contains("focus-visible") {
            push("state-outline-removed", "outline removed with no focus-visible replacement".into());
        }
    }
    if (lower.contains("<button") || lower.contains("role=\"button\"")) && !lower.contains("disabled") {
        push("state-disabled-missing", "buttons present but no disabled state anywhere".into());
    }
    if lower.contains("transition: all") || lower.contains("transition:all") || lower.contains("transition : all") || lower.contains("transition :all") || lower.contains("transition-all") {
        push("motion-transition-all", "transition: all animates layout accidents too — name the properties".into());
    }
    // `transition: none` inside a reduced-motion guard is not motion.
    let motion_src = lower
        .replace("transition:none", "")
        .replace("transition: none", "")
        .replace("animation:none", "")
        .replace("animation: none", "");
    let animated = motion_src.contains("animation") || motion_src.contains("transition") || motion_src.contains("@keyframes");
    if animated && !lower.contains("prefers-reduced-motion") {
        push("motion-no-reduced", "motion present with no prefers-reduced-motion guard".into());
    }

    // Cheap-look tells. Each is checked inside its own declaration so
    // unrelated rules elsewhere in the file cannot trigger it.
    let mut from = 0;
    while let Some(i) = lower[from..].find("backdrop-filter") {
        let at = from + i + "backdrop-filter".len();
        from = at;
        if declaration_value(&lower, at).is_some_and(|d| d.contains("blur")) {
            push("cheap-glass", "frosted glass surface — premium depth is border, shadow and spacing, not blur".into());
            break;
        }
    }
    let mut from = 0;
    while let Some(i) = lower[from..].find("linear-gradient(") {
        let at = from + i + "linear-gradient(".len();
        from = at;
        let inner = &lower[at..lower[at..].find(')').map(|e| at + e).unwrap_or(lower.len())];
        if inner.contains("purple") || inner.contains("violet") || inner.contains("#8b5cf6") || inner.contains("#a855f7") {
            push("cheap-purple-gradient", "purple gradient — the fastest way to look machine-made".into());
            break;
        }
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

const USAGE: &str = "usage: kerfwell [--json] [--min N] <path>...";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut json = false;
    let mut min = 1usize;
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut i = 0;
    let mut only_paths = false;
    while i < args.len() {
        let arg = args[i].as_str();
        if only_paths {
            paths.push(PathBuf::from(arg));
        } else if arg == "--" {
            only_paths = true;
        } else if arg == "--json" {
            json = true;
        } else if arg == "--min" || arg.starts_with("--min=") {
            let value = if arg == "--min" {
                i += 1;
                args.get(i).cloned()
            } else {
                Some(arg["--min=".len()..].to_string())
            };
            min = value
                .and_then(|v| v.parse::<usize>().ok())
                .filter(|n| *n >= 1)
                .unwrap_or_else(|| {
                    eprintln!("--min needs a number of 1 or more\n{USAGE}");
                    exit(1);
                });
        } else if arg == "-h" || arg == "--help" {
            println!("{USAGE}\n  --json     print findings as JSON\n  --min N    exit 2 only at N or more findings (default 1)");
            return;
        } else if arg == "-V" || arg == "--version" {
            println!("kerfwell {}", env!("CARGO_PKG_VERSION"));
            return;
        } else if arg.starts_with("--") {
            eprintln!("unknown option: {arg}\n{USAGE}");
            exit(1);
        } else {
            paths.push(PathBuf::from(arg));
        }
        i += 1;
    }
    if paths.is_empty() {
        eprintln!("{USAGE}");
        exit(1);
    }
    let mut files = Vec::new();
    let mut visited = HashSet::new();
    for p in &paths {
        if !p.exists() {
            eprintln!("no such path: {}", p.display());
            exit(1);
        }
        if p.is_file() && !is_scannable(p) {
            eprintln!("warning: skipping unscannable file: {}", p.display());
        }
        collect(p, &mut files, &mut visited);
    }
    files.sort();
    // The same file reached twice (repeated or overlapping paths)
    // must not double its findings.
    let mut seen = HashSet::new();
    files.retain(|f| {
        let key = fs::canonicalize(f).unwrap_or_else(|_| f.clone());
        seen.insert(key)
    });
    let mut findings = Vec::new();
    for f in &files {
        match fs::read_to_string(f) {
            Ok(src) => check(&f.display().to_string(), &src, &mut findings),
            Err(e) => eprintln!("warning: could not read {}: {e}", f.display()),
        }
    }
    if json {
        println!("[");
        for (n, f) in findings.iter().enumerate() {
            println!(
                "  {{\"file\":\"{}\",\"rule\":\"{}\",\"detail\":\"{}\"}}{}",
                json_escape(&f.file),
                f.rule,
                json_escape(&f.detail),
                if n + 1 < findings.len() { "," } else { "" }
            );
        }
        println!("]");
    } else {
        for f in &findings {
            println!("{} [{}] {}", f.file, f.rule, f.detail);
        }
        println!("{} finding(s) in {} file(s)", findings.len(), files.len());
    }
    exit(if findings.len() >= min { 2 } else { 0 });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(src: &str) -> Vec<&'static str> {
        let mut out = Vec::new();
        check("t.css", src, &mut out);
        out.iter().map(|f| f.rule).collect()
    }

    #[test]
    fn clean_css_is_quiet() {
        let css = ".card{padding:24px;margin:16px;border-radius:12px;color:#1c2420;background:#faf8f4;font-size:16px} \
                   .btn:hover{background:#e8e2d6}.btn:focus-visible{outline:2px solid #1c5c46} \
                   button:disabled{opacity:.5} @media (prefers-reduced-motion: reduce){*{transition:none}} \
                   .btn{transition:background-color .18s}";
        assert!(rules(css).is_empty(), "{:?}", rules(css));
    }

    #[test]
    fn off_grid_spacing_flagged() {
        let css = ".a{padding:13px;margin:7px;gap:11px}";
        assert!(rules(css).contains(&"spacing-off-grid"));
    }

    #[test]
    fn longhand_spacing_counted_once() {
        // Two off-grid values, below the threshold of three. Counting
        // padding-left under both `padding` and `left` would flag it.
        let css = ".a{padding-left:13px;margin-top:7px}";
        assert!(!rules(css).contains(&"spacing-off-grid"), "{:?}", rules(css));
    }

    #[test]
    fn border_widths_are_not_spacing() {
        let css = ".a{border-top:1px solid #000;border-left:1px solid #000;border-right:1px solid #000}";
        assert!(!rules(css).contains(&"spacing-off-grid"), "{:?}", rules(css));
    }

    #[test]
    fn tailwind_gap_counted_once() {
        // `gap-[` contains `p-[`; two values must stay under threshold.
        let html = "<div class=\"gap-[13px] gap-[7px]\"></div>";
        assert!(!rules(html).contains(&"spacing-off-grid"), "{:?}", rules(html));
        let html = "<div class=\"gap-[13px] gap-[7px] mt-[11px]\"></div>";
        assert!(rules(html).contains(&"spacing-off-grid"), "{:?}", rules(html));
    }

    #[test]
    fn non_ascii_text_does_not_panic() {
        let css = ".a{padding:/* café ☕ */ 13px;margin:7px;gap:11px}";
        assert!(rules(css).contains(&"spacing-off-grid"));
    }

    #[test]
    fn low_contrast_flagged() {
        let css = ".a{color:#9aa3ad;background:#ffffff}";
        assert!(rules(css).contains(&"contrast-low"));
    }

    #[test]
    fn background_color_is_not_text_color() {
        let css = ".a{background-color:#ffffff;color:#000000}";
        assert!(!rules(css).contains(&"contrast-low"), "{:?}", rules(css));
    }

    #[test]
    fn eight_digit_hex_contrast_checked() {
        let css = ".a{color:#9aa3adff;background:#ffffffff}";
        assert!(rules(css).contains(&"contrast-low"));
    }

    #[test]
    fn hover_without_focus_flagged() {
        let css = ".a:hover{color:#000000}";
        assert!(rules(css).contains(&"state-focus-missing"));
    }

    #[test]
    fn transition_all_without_space_flagged() {
        assert!(rules(".a{transition:all .3s}").contains(&"motion-transition-all"));
    }
    #[test]
    fn outline_none_with_spaces_flagged() {
        assert!(rules(".a{outline : none}").contains(&"state-outline-removed"));
    }
    #[test]
    fn outline_removed_inside_focus_still_flagged() {
        let css = ".a:focus{outline:none}";
        assert!(rules(css).contains(&"state-outline-removed"));
    }

    #[test]
    fn unrelated_purple_and_blur_not_flagged() {
        let css = ".a{background:linear-gradient(#ffffff,#eeeeee);color:purple} \
                   .b{filter:blur(2px)} .c{backdrop-filter:brightness(1.1)}";
        let r = rules(css);
        assert!(!r.contains(&"cheap-purple-gradient"), "{r:?}");
        assert!(!r.contains(&"cheap-glass"), "{r:?}");
    }

    #[test]
    fn contrast_math_sane() {
        assert!(contrast((0, 0, 0), (255, 255, 255)) > 20.0);
        assert!(contrast((255, 255, 255), (255, 255, 255)) < 1.01);
    }
}
