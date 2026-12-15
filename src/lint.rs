use std::collections::HashMap;

use rumdl_lib::{
    config::{Config, default_registry, primary_alias},
    markdownlint_config::MarkdownlintConfig,
    rules::all_rules,
    utils::fix_utils::apply_warning_fixes,
};
use serde::Serialize;
use serde_json::{Map, Value};

#[derive(Debug, Serialize)]
pub struct LintResult {
    pub errors: Vec<LintIssue>,
    pub fixed_content: String,
}

#[derive(Debug, Serialize)]
pub struct LintIssue {
    pub line: usize,
    pub rule: String,
    pub description: String,
    pub detail: String,
    pub context: String,
}

pub fn lint_markdown(
    content: &str,
    settings: Option<Map<String, Value>>,
) -> Result<LintResult, String> {
    let settings = settings.unwrap_or_default().into_iter().collect();
    let mut sourced = MarkdownlintConfig(settings).map_to_sourced_rumdl_config(None);
    sourced.isolated = true;
    let mut config = Config::from(
        sourced
            .validate(default_registry())
            .map_err(|error| error.to_string())?,
    );
    // Preserve markdownlint defaults where rumdl chooses a different style.
    let tabs = &mut config.rules.entry("MD010".into()).or_default().values;
    tabs.entry("spaces-per-tab".into()).or_insert(1.into());
    tabs.entry("code-blocks".into()).or_insert(true.into());
    config
        .rules
        .entry("MD060".into())
        .or_default()
        .values
        .entry("style".into())
        .or_insert("any".into());

    // Keep the old default rule set. rumdl also ships its own rules, including
    // checks that require a filesystem or a workspace index.
    let rules: Vec<_> = all_rules(&config)
        .into_iter()
        .filter(|rule| {
            let name = rule.name();
            let legacy =
                ("MD001"..="MD060").contains(&name) && !matches!(name, "MD002" | "MD006" | "MD057");
            let enabled = !config.global.has_enable_list()
                || config.global.enable.iter().any(|id| id == name);
            legacy && enabled && !config.global.disable.iter().any(|id| id == name)
        })
        .collect();
    let descriptions: HashMap<_, _> = rules
        .iter()
        .map(|rule| (rule.name(), rule.description()))
        .collect();
    let mut warnings = rumdl_lib::lint(
        content,
        &rules,
        false,
        config.global.flavor,
        None,
        Some(&config),
    )
    .map_err(|error| error.to_string())?;
    warnings.sort_by(|a, b| (a.line, &a.rule_name).cmp(&(b.line, &b.rule_name)));

    let fixed_content = apply_warning_fixes(content, &warnings)?;
    let lines: Vec<_> = content.trim_start_matches('\u{feff}').lines().collect();
    let mut errors = Vec::with_capacity(warnings.len());
    for warning in warnings {
        let id = warning.rule_name.as_deref().unwrap_or("");
        let rule = match primary_alias(id) {
            Some(alias) => format!("{id}/{alias}"),
            None => id.to_owned(),
        };
        let context = lines
            .get(warning.line.saturating_sub(1))
            .map(|line| {
                let width = if warning.end_line == warning.line {
                    warning.end_column.saturating_sub(warning.column)
                } else {
                    line.len()
                };
                line.chars()
                    .skip(warning.column.saturating_sub(1))
                    .take(width)
                    .collect()
            })
            .unwrap_or_default();
        errors.push(LintIssue {
            line: warning.line,
            rule,
            description: descriptions.get(id).copied().unwrap_or(id).to_owned(),
            detail: warning.message,
            context,
        });
    }

    Ok(LintResult {
        errors,
        fixed_content,
    })
}
