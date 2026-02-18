use sysinfo::System;

/// How to match a process name/command line against a category.
#[derive(Clone, Debug)]
pub enum MatchKind {
    /// Matches if the process name starts with this string (case-insensitive).
    Prefix(String),
    /// Matches if the process name or command line contains this string (case-insensitive).
    Contains(String),
}

/// A category definition: human-readable label, display color, and match patterns.
#[derive(Clone, Debug)]
pub struct CategoryDef {
    pub label: &'static str,
    pub color: (f64, f64, f64), // RGB 0.0–1.0
    pub patterns: Vec<MatchKind>,
}

/// One entry in the categorized results.
#[derive(Clone, Debug)]
pub struct CategoryMemory {
    pub label: &'static str,
    pub color: (f64, f64, f64),
    pub bytes: u64,
    pub process_count: u32,
}

/// Full breakdown: categories sorted by bytes descending.
#[derive(Clone, Debug, Default)]
pub struct ProcessMemoryBreakdown {
    pub categories: Vec<CategoryMemory>,
    pub total_categorized_bytes: u64,
}

/// Uncategorized processes below this threshold are silently ignored.
const OTHER_THRESHOLD_BYTES: u64 = 500 * 1024 * 1024; // 500 MiB

pub fn default_categories() -> Vec<CategoryDef> {
    vec![
        CategoryDef {
            label: "Chrome",
            color: (0.26, 0.52, 0.96),
            patterns: vec![
                MatchKind::Contains("google chrome".into()),
                MatchKind::Prefix("chrome".into()),
                MatchKind::Prefix("chromium".into()),
            ],
        },
        CategoryDef {
            label: "Firefox",
            color: (1.0, 0.44, 0.22),
            patterns: vec![
                MatchKind::Prefix("firefox".into()),
                MatchKind::Contains("firefox".into()),
            ],
        },
        CategoryDef {
            label: "Safari",
            color: (0.0, 0.42, 1.0),
            patterns: vec![
                MatchKind::Prefix("safari".into()),
                MatchKind::Contains("safari".into()),
            ],
        },
        CategoryDef {
            label: "Arc",
            color: (0.49, 0.23, 0.93),
            patterns: vec![
                MatchKind::Prefix("arc".into()),
                MatchKind::Contains("/arc".into()),
            ],
        },
        CategoryDef {
            label: "Brave",
            color: (0.98, 0.33, 0.17),
            patterns: vec![
                MatchKind::Prefix("brave".into()),
                MatchKind::Contains("brave browser".into()),
            ],
        },
        CategoryDef {
            label: "Claude Code",
            color: (0.80, 0.47, 0.36),
            patterns: vec![
                MatchKind::Prefix("claude".into()),
            ],
        },
        CategoryDef {
            label: "VS Code",
            color: (0.0, 0.48, 0.80),
            patterns: vec![
                MatchKind::Contains("visual studio code".into()),
                MatchKind::Contains("code helper".into()),
                MatchKind::Contains("vscode".into()),
                MatchKind::Contains("code-server".into()),
            ],
        },
        CategoryDef {
            label: "Cursor",
            color: (0.0, 0.74, 0.83),
            patterns: vec![
                MatchKind::Contains("cursor".into()),
            ],
        },
        CategoryDef {
            label: "Slack",
            color: (0.29, 0.08, 0.29),
            patterns: vec![
                MatchKind::Prefix("slack".into()),
                MatchKind::Contains("slack".into()),
            ],
        },
        CategoryDef {
            label: "Discord",
            color: (0.35, 0.40, 0.95),
            patterns: vec![
                MatchKind::Prefix("discord".into()),
                MatchKind::Contains("discord".into()),
            ],
        },
        CategoryDef {
            label: "Spotify",
            color: (0.12, 0.84, 0.38),
            patterns: vec![
                MatchKind::Prefix("spotify".into()),
            ],
        },
        CategoryDef {
            label: "Docker",
            color: (0.14, 0.59, 0.93),
            patterns: vec![
                MatchKind::Prefix("docker".into()),
                MatchKind::Prefix("containerd".into()),
                MatchKind::Prefix("runc".into()),
            ],
        },
        CategoryDef {
            label: "Node.js",
            color: (0.20, 0.60, 0.20),
            patterns: vec![
                MatchKind::Prefix("node".into()),
                MatchKind::Prefix("npm".into()),
                MatchKind::Prefix("npx".into()),
                MatchKind::Prefix("yarn".into()),
                MatchKind::Prefix("pnpm".into()),
                MatchKind::Prefix("bun".into()),
                MatchKind::Prefix("deno".into()),
            ],
        },
        CategoryDef {
            label: "Python",
            color: (0.22, 0.46, 0.67),
            patterns: vec![
                MatchKind::Prefix("python".into()),
                MatchKind::Prefix("python3".into()),
                MatchKind::Prefix("pip".into()),
            ],
        },
        CategoryDef {
            label: "Java",
            color: (0.85, 0.35, 0.20),
            patterns: vec![
                MatchKind::Prefix("java".into()),
                MatchKind::Contains("gradle".into()),
                MatchKind::Contains("maven".into()),
            ],
        },
        CategoryDef {
            label: "Rust",
            color: (0.85, 0.45, 0.20),
            patterns: vec![
                MatchKind::Prefix("rustc".into()),
                MatchKind::Prefix("cargo".into()),
                MatchKind::Prefix("rust-analyzer".into()),
            ],
        },
        CategoryDef {
            label: "Go",
            color: (0.0, 0.68, 0.84),
            patterns: vec![
                MatchKind::Contains("/go/bin/".into()),
                MatchKind::Prefix("gopls".into()),
            ],
        },
        CategoryDef {
            label: "PostgreSQL",
            color: (0.30, 0.45, 0.65),
            patterns: vec![
                MatchKind::Prefix("postgres".into()),
                MatchKind::Prefix("pg_".into()),
            ],
        },
        CategoryDef {
            label: "MySQL",
            color: (0.0, 0.55, 0.75),
            patterns: vec![
                MatchKind::Prefix("mysql".into()),
                MatchKind::Prefix("mariadb".into()),
            ],
        },
        CategoryDef {
            label: "Redis",
            color: (0.85, 0.20, 0.20),
            patterns: vec![
                MatchKind::Prefix("redis".into()),
            ],
        },
        CategoryDef {
            label: "Zoom",
            color: (0.18, 0.55, 1.0),
            patterns: vec![
                MatchKind::Prefix("zoom".into()),
                MatchKind::Contains("zoom.us".into()),
            ],
        },
    ]
}

/// Categorize all processes by pattern matching. First-match-wins.
/// Processes not matching any category and using >= 500 MiB go into "Other".
pub fn categorize_processes(sys: &System) -> ProcessMemoryBreakdown {
    let categories = default_categories();
    let mut cat_bytes: Vec<u64> = vec![0; categories.len()];
    let mut cat_counts: Vec<u32> = vec![0; categories.len()];
    let mut other_bytes: u64 = 0;
    let mut other_count: u32 = 0;

    for (_pid, process) in sys.processes() {
        let mem = process.memory();
        if mem == 0 {
            continue;
        }

        let proc_name = process.name().to_string_lossy().to_lowercase();
        let cmd_line: String = process
            .cmd()
            .iter()
            .map(|s| s.to_string_lossy().to_lowercase().to_string())
            .collect::<Vec<_>>()
            .join(" ");

        let mut matched = false;
        for (idx, cat) in categories.iter().enumerate() {
            if matches_category(&proc_name, &cmd_line, cat) {
                cat_bytes[idx] += mem;
                cat_counts[idx] += 1;
                matched = true;
                break;
            }
        }

        if !matched && mem >= OTHER_THRESHOLD_BYTES {
            other_bytes += mem;
            other_count += 1;
        }
    }

    let mut result: Vec<CategoryMemory> = Vec::new();

    for (idx, cat) in categories.iter().enumerate() {
        if cat_bytes[idx] > 0 {
            result.push(CategoryMemory {
                label: cat.label,
                color: cat.color,
                bytes: cat_bytes[idx],
                process_count: cat_counts[idx],
            });
        }
    }

    if other_bytes > 0 {
        result.push(CategoryMemory {
            label: "Other",
            color: (0.6, 0.6, 0.6),
            bytes: other_bytes,
            process_count: other_count,
        });
    }

    result.sort_by(|a, b| b.bytes.cmp(&a.bytes));

    let total = result.iter().map(|c| c.bytes).sum();

    ProcessMemoryBreakdown {
        categories: result,
        total_categorized_bytes: total,
    }
}

fn matches_category(proc_name: &str, cmd_line: &str, cat: &CategoryDef) -> bool {
    for pattern in &cat.patterns {
        match pattern {
            MatchKind::Prefix(p) => {
                let p_lower = p.to_lowercase();
                if proc_name.starts_with(&p_lower) {
                    return true;
                }
            }
            MatchKind::Contains(p) => {
                let p_lower = p.to_lowercase();
                if proc_name.contains(&p_lower) || cmd_line.contains(&p_lower) {
                    return true;
                }
            }
        }
    }
    false
}
