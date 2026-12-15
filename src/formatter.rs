// SPDX-License-Identifier: Apache-2.0

//! Output Formatting
//!
//! Transforms JSON API responses into human-readable formats (table, YAML, CSV).

use serde_json::Value;

use crate::table_layout::{one_line, truncate, ColumnFit, TableStyle};
use std::fmt::Write;
use std::io::IsTerminal;

/// Color emission mode.
///
/// Resolved from CLI flags and environment in [`OutputPipeline::from_matches`].
/// `Auto` means "let the resolver decide based on TTY / `NO_COLOR` / `CI` / etc."
/// (Resolver is implemented in Step 2; for now `Auto` is just stored.)
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ColorMode {
    #[default]
    Auto,
    Always,
    Never,
}

/// Errors that can occur while constructing or running the output pipeline.
#[derive(Debug, thiserror::Error)]
pub enum FormatError {
    #[error("unknown output format: {0}")]
    UnknownFormat(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid --query expression: {0}")]
    InvalidQuery(String),
    #[error("--query evaluation failed: {0}")]
    QueryEvaluation(String),
}

/// Composable output pipeline.
///
/// Built once at dispatch time from CLI matches, then threaded through the
/// executor and applied per response (or per page during `--page-all`).
///
/// In Step 1 it carries only `format` and `color_mode` and behaves identically
/// to the prior `&OutputFormat` threading. Later steps layer in field
/// projection, jq filtering, and template rendering.
#[derive(Debug, Clone, Default)]
pub struct OutputPipeline {
    pub format: OutputFormat,
    pub color_mode: ColorMode,
    /// When true, suppress all stdout output. Errors still flow to stderr.
    pub quiet: bool,
    /// Optional JMESPath expression applied to every response before formatting.
    pub query: Option<String>,
    /// Columns from the operation's `x-fern-cli-table` extension. Used only
    /// for `table` output without `--query`; `None` keeps the generic table.
    pub table_columns: Option<Vec<crate::table_columns::TableColumn>>,
    /// Widths shared by the pages of a streamed `--page-all` table.
    #[doc(hidden)]
    pub table_page_widths: crate::table_columns::PageWidths,
    /// One-line confirmation the root `CliApp` writes to stderr after the
    /// output, e.g. `✓ Send a message: 201 Created`. Set by the OpenAPI
    /// binding for mutating operations run from a terminal.
    pub confirmation: Option<String>,
    /// Fields picked with the configured field picker (`--properties`).
    /// Non-table formats keep only these fields of each record; `table`
    /// output uses `table_columns`.
    pub projection: Option<Vec<crate::table_columns::TableColumn>>,
    /// Dotted path to the rows of a list response, from the operation's
    /// `x-fern-pagination` `results`. `table`, `csv` and `jsonl` render the
    /// array there instead of guessing which field holds the rows.
    pub list_path: Option<String>,
    /// The response is one resource, not a list: `table`, `csv` and `jsonl`
    /// render an object as a single record even when it has array fields.
    pub record: bool,
}

impl OutputPipeline {
    /// Build a pipeline from parsed CLI matches.
    ///
    /// Resolves the output format with this precedence when `--format` is
    /// **not** passed:
    ///   1. an explicit `--format` flag, or the `--human` shorthand
    ///      (always wins);
    ///   2. the per-binary `<NAME>_OUTPUT` env var, if set to a valid format
    ///      (`NAME` is `app_name` uppercased with `-` → `_`, mirroring the
    ///      `<NAME>_LOG` logging convention);
    ///   3. a TTY-aware default — `table` when stdout is an interactive
    ///      terminal, `json` when piped or redirected.
    ///
    /// An invalid `<NAME>_OUTPUT` value is ignored (falls through to the
    /// TTY-aware default), so a stray env var never breaks the CLI.
    ///
    /// Returns `Err(FormatError::UnknownFormat)` for unrecognised
    /// `--format` values. Callers should map this into their error type
    /// (e.g. `CliError::Validation`).
    pub fn from_matches(matches: &clap::ArgMatches, app_name: &str) -> Result<Self, FormatError> {
        let flag = |id: &str| {
            matches
                .try_get_one::<bool>(id)
                .ok()
                .flatten()
                .copied()
                .unwrap_or(false)
        };
        let format = match matches.get_one::<String>("format") {
            Some(s) => OutputFormat::parse(s).map_err(FormatError::UnknownFormat)?,
            None if flag("human") => OutputFormat::Table,
            None => {
                let env_var = format!("{}_OUTPUT", app_name.to_uppercase().replace('-', "_"));
                // Profile above env when one is selected, as everywhere
                // else (`outranks_env`). `profiles create`
                // validated the stored value, so an unparseable one here can
                // only come from a hand-edited file — treated the same way a
                // bad `<NAME>_OUTPUT` is, by falling through to the
                // TTY-aware default rather than failing the command.
                let env_value = if crate::profiles::outranks_env() {
                    crate::profiles::format().or_else(|| std::env::var(env_var).ok())
                } else {
                    std::env::var(env_var).ok().or_else(crate::profiles::format)
                };
                resolve_default_format(env_value.as_deref(), std::io::stdout().is_terminal())
            }
        };
        let quiet = matches
            .try_get_one::<bool>("quiet")
            .ok()
            .flatten()
            .copied()
            .unwrap_or(false);
        let query = matches
            .try_get_one::<String>("query")
            .ok()
            .flatten()
            .cloned();
        // Validate the expression eagerly so typos are caught before the
        // request is sent.
        if let Some(ref expr) = query {
            jmespath::compile(expr).map_err(|e| FormatError::InvalidQuery(e.to_string()))?;
        }
        Ok(Self {
            format,
            color_mode: ColorMode::Auto,
            quiet,
            query,
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
        })
    }

    /// Render `table`, `csv` and `jsonl` rows from the array at `path`.
    pub fn with_list_path(mut self, path: Option<String>) -> Self {
        self.list_path = path;
        self
    }

    /// Render an object response as one record. See [`Self::record`].
    pub fn with_record(mut self, record: bool) -> Self {
        self.record = record;
        self
    }

    /// Render `table` output with these columns instead of every field.
    pub fn with_table_columns(
        mut self,
        columns: Option<Vec<crate::table_columns::TableColumn>>,
    ) -> Self {
        self.table_columns = columns;
        self
    }

    fn render(&self, value: &Value, paginated: bool, is_first_page: bool) -> String {
        // `--query` has already reshaped the response; its result is not a page.
        // `--properties` picks row fields, so it reads the rows in every format.
        let rows = match (&self.format, &self.list_path, &self.query) {
            (format, Some(path), None)
                if matches!(format, OutputFormat::Table | OutputFormat::Csv | OutputFormat::Jsonl)
                    || self.projection.is_some() =>
            {
                results_at(value, path)
            }
            _ => None,
        };
        let value = rows.as_deref().unwrap_or(value);
        let projected;
        let value = match (&self.format, &self.projection) {
            (OutputFormat::Table, _) | (_, None) => value,
            (_, Some(columns)) => {
                projected = crate::table_columns::project(value, columns);
                &projected
            }
        };
        if let (OutputFormat::Table, None, Some(columns)) =
            (&self.format, &self.query, &self.table_columns)
        {
            let emit_header = !paginated || is_first_page;
            let rendered = if paginated {
                self.table_page_widths.with(|widths| {
                    if is_first_page {
                        *widths = None;
                    }
                    crate::table_columns::render(value, columns, emit_header, Some(widths))
                })
            } else {
                crate::table_columns::render(value, columns, emit_header, None)
            };
            if let Some(rendered) = rendered {
                return rendered;
            }
        }
        if self.record && self.query.is_none() && value.is_object() {
            match self.format {
                OutputFormat::Table => return format_record_table(value),
                OutputFormat::Csv => return format_csv(&Value::Array(vec![value.clone()])),
                OutputFormat::Jsonl => return serde_json::to_string(value).unwrap_or_default(),
                _ => {}
            }
        }
        if paginated && self.format == OutputFormat::Table {
            return self.table_page_widths.with_generic(|layout| {
                if is_first_page {
                    *layout = None;
                }
                format_table_styled(value, is_first_page, TableStyle::detect(), Some(layout))
            });
        }
        if paginated {
            format_value_paginated(value, &self.format, is_first_page)
        } else {
            format_value(value, &self.format)
        }
    }

    /// Whether the pipeline is in raw mode (bypass formatting).
    pub fn is_raw(&self) -> bool {
        self.format == OutputFormat::Raw
    }

    /// Whether the pipeline is in HTTP mode (full HTTP response output).
    pub fn is_http(&self) -> bool {
        self.format == OutputFormat::Http
    }

    /// Render `value` to `out`, appending a trailing newline.
    ///
    /// When `quiet` is set, this is a no-op — the value is silently discarded.
    /// When a `--query` expression is set, it is applied before formatting.
    pub fn emit<W: std::io::Write>(
        &self,
        out: &mut W,
        value: &Value,
        paginated: bool,
        is_first_page: bool,
    ) -> Result<(), FormatError> {
        if self.quiet {
            return Ok(());
        }
        // Avoid cloning when no --query is set (the common path).
        let owned;
        let effective = match &self.query {
            Some(_) => {
                owned = self.apply_query(value)?;
                &owned
            }
            None => value,
        };
        let rendered = self.render(effective, paginated, is_first_page);
        writeln!(out, "{rendered}")?;
        Ok(())
    }

    /// Render a single record (a request preview, a status object) to `out`.
    ///
    /// Same as [`emit`](Self::emit) except that in `table` mode the value is
    /// always laid out as a key/value table. The list heuristic used for API
    /// responses would otherwise pick the first non-empty array in the object
    /// (for example a `headers` list) and render only that.
    pub fn emit_record<W: std::io::Write>(
        &self,
        out: &mut W,
        value: &Value,
    ) -> Result<(), FormatError> {
        if self.quiet {
            return Ok(());
        }
        let owned;
        let effective = match &self.query {
            Some(_) => {
                owned = self.apply_query(value)?;
                &owned
            }
            None => value,
        };
        let rendered = match self.format {
            OutputFormat::Table => format_record_table(effective),
            _ => format_value(effective, &self.format),
        };
        writeln!(out, "{rendered}")?;
        Ok(())
    }

    /// Render a pre-projected `value` to `out` without applying `--query`.
    ///
    /// Used by streaming paths that have already applied `apply_query_streaming`
    /// and want to emit the result without re-projecting.
    pub fn emit_raw<W: std::io::Write>(
        &self,
        out: &mut W,
        value: &Value,
        paginated: bool,
        is_first_page: bool,
    ) -> Result<(), FormatError> {
        if self.quiet {
            return Ok(());
        }
        let rendered = self.render(value, paginated, is_first_page);
        writeln!(out, "{rendered}")?;
        Ok(())
    }

    /// Apply the `--query` JMESPath expression to `value`.
    ///
    /// Returns the projected value, or the original value unchanged when no
    /// query is configured.
    pub fn apply_query(&self, value: &Value) -> Result<Value, FormatError> {
        match &self.query {
            None => Ok(value.clone()),
            Some(expr_str) => apply_jmespath(value, expr_str),
        }
    }

    /// Apply `--query` and return `None` when the projection is null.
    ///
    /// Used by streaming paths: events whose projection is `null` are
    /// suppressed, enabling `--query` as a per-event filter.
    pub fn apply_query_streaming(&self, value: &Value) -> Result<Option<Value>, FormatError> {
        match &self.query {
            None => Ok(Some(value.clone())),
            Some(expr_str) => {
                let result = apply_jmespath(value, expr_str)?;
                if result.is_null() {
                    Ok(None)
                } else {
                    Ok(Some(result))
                }
            }
        }
    }
}

/// Resolve the default output format when no `--format` flag was passed.
///
/// Implements steps 2–3 of the [`OutputPipeline::from_matches`] precedence:
///   - if `env_value` is a valid format string, use it;
///   - otherwise fall back to the TTY-aware default — [`OutputFormat::Table`]
///     when stdout is an interactive terminal, [`OutputFormat::Json`] when
///     piped or redirected.
///
/// An unset or invalid `env_value` is treated identically (ignored), so a
/// stray `<NAME>_OUTPUT` value never breaks the CLI.
///
/// Pure (no IO) so it can be unit-tested by injecting `stdout_is_terminal`.
fn resolve_default_format(env_value: Option<&str>, stdout_is_terminal: bool) -> OutputFormat {
    if let Some(parsed) = env_value.and_then(|v| OutputFormat::parse(v).ok()) {
        return parsed;
    }
    if stdout_is_terminal {
        OutputFormat::Table
    } else {
        OutputFormat::Json
    }
}

/// `--format` value placeholder: the accepted values, so `--help` reads
/// `--format <json|table|...>` instead of an opaque `<FORMAT>`.
pub const FORMAT_VALUE_NAME: &str = "json|table|yaml|csv|raw|jsonl|http";

/// `--format` values offered on TAB.
pub const FORMAT_VALUES: &[&str] = &["json", "table", "yaml", "csv", "raw", "jsonl", "http"];

/// Supported output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// Pretty-printed JSON (default).
    #[default]
    Json,
    /// Aligned text table.
    Table,
    /// YAML.
    Yaml,
    /// Comma-separated values.
    Csv,
    /// Raw server bytes — no parsing, no transformation.
    Raw,
    /// JSONL / NDJSON — one compact JSON value per line.
    Jsonl,
    /// Full HTTP response (status line + headers + body) — like `curl -i`.
    Http,
}

impl OutputFormat {
    /// Parse from a string argument.
    ///
    /// Returns `Ok(format)` for known values, or `Err(unknown_value)` if the
    /// string is not recognised.  Call sites should warn the user on `Err` and
    /// decide whether to fall back to JSON or surface an error.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "json" => Ok(Self::Json),
            "table" => Ok(Self::Table),
            "yaml" | "yml" => Ok(Self::Yaml),
            "csv" => Ok(Self::Csv),
            "raw" => Ok(Self::Raw),
            "jsonl" | "ndjson" => Ok(Self::Jsonl),
            "http" => Ok(Self::Http),
            other => Err(other.to_string()),
        }
    }

    /// Parse from a string argument, falling back to JSON for unknown values.
    ///
    /// Prefer `parse()` at call sites where you want to surface a warning.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Self {
        Self::parse(s).unwrap_or(Self::Json)
    }

    /// Whether this format is meant for a program rather than a person.
    ///
    /// Drives the error contract in [`crate::error::write_error_json`]: machine
    /// formats get the structured envelope on stdout, human formats get one
    /// line on stderr. `Raw` and `Http` are human-side here — they mean "hand
    /// me the server's bytes", so an envelope of ours on stdout would corrupt
    /// what the caller asked for.
    pub fn is_machine_readable(&self) -> bool {
        matches!(self, Self::Json | Self::Jsonl | Self::Yaml)
    }
}

/// Resolve the output format from *raw* argv, for use before clap has parsed.
///
/// The error path runs outside the parsed-matches world (a spec can fail to
/// load before any `ArgMatches` exists), but it must land on the same format
/// the success path would have chosen, so this mirrors
/// [`OutputPipeline::from_matches`]: an explicit `--format` or `--human`
/// wins, then `<NAME>_OUTPUT`, then the TTY-aware default. Unknown `--format`
/// values fall through to the default rather than erroring — the format
/// resolution performed by clap already reports those.
pub fn resolve_format_from_raw_args(args: &[String], app_name: &str) -> OutputFormat {
    // Anything after `--` belongs to the command being invoked, not to us.
    let args = args_before_separator(args);
    if let Some(parsed) = explicit_format_arg(args).and_then(|v| OutputFormat::parse(&v).ok()) {
        return parsed;
    }
    // Deliberately no `--json` rung: on every endpoint with a request body
    // `--json` is that body's flag, so reading it as a format would make
    // `create --json '{...}'` silently pin the output format too.
    if args.iter().any(|a| a == "--human") {
        return OutputFormat::Table;
    }
    let env_var = format!("{}_OUTPUT", app_name.to_uppercase().replace('-', "_"));
    let env_value = std::env::var(env_var).ok();
    resolve_default_format(env_value.as_deref(), std::io::stdout().is_terminal())
}

/// True when argv carries an explicit `--format` naming a machine format.
///
/// Distinct from "the resolved format is machine-readable", which is also true
/// for a plain pipe. Callers that change *what* a command does — rather than
/// how its output is rendered — must key off the explicit request only.
pub fn explicit_machine_format(args: &[String]) -> bool {
    explicit_format_arg(args_before_separator(args))
        .and_then(|v| OutputFormat::parse(&v).ok())
        .is_some_and(|f| f.is_machine_readable())
}

/// The leading slice of argv that clap treats as our own flags.
fn args_before_separator(args: &[String]) -> &[String] {
    match args.iter().position(|a| a == "--") {
        Some(i) => &args[..i],
        None => args,
    }
}

/// Extract the value of an explicit `--format` / `--format=` flag from argv.
fn explicit_format_arg(args: &[String]) -> Option<String> {
    for (i, a) in args.iter().enumerate() {
        if let Some(rest) = a.strip_prefix("--format=") {
            return Some(rest.to_string());
        }
        if a == "--format" {
            return args.get(i + 1).cloned();
        }
    }
    None
}

/// Format a JSON value according to the specified output format.
pub fn format_value(value: &Value, format: &OutputFormat) -> String {
    match format {
        OutputFormat::Json => serde_json::to_string_pretty(value).unwrap_or_default(),
        OutputFormat::Table => format_table(value),
        OutputFormat::Yaml => format_yaml(value),
        OutputFormat::Csv => format_csv(value),
        // Defensive fallback; the executor normally bypasses format_value.
        OutputFormat::Raw => serde_json::to_string(value).unwrap_or_default(),
        OutputFormat::Jsonl => format_jsonl(value),
        // Defensive fallback; the executor normally bypasses format_value for Http.
        OutputFormat::Http => serde_json::to_string(value).unwrap_or_default(),
    }
}

/// Format a JSON value for a paginated page.
///
/// When auto-paginating with `--page-all`, CSV and table formats should only
/// emit column headers on the **first** page so that each subsequent page
/// contains only data rows, making the combined output machine-parseable.
///
/// For JSON the output is compact (one JSON object per line / NDJSON).
/// For YAML each page is prefixed with a `---` document separator so the
/// combined stream is a valid YAML multi-document file.
pub fn format_value_paginated(value: &Value, format: &OutputFormat, is_first_page: bool) -> String {
    match format {
        OutputFormat::Json => serde_json::to_string(value).unwrap_or_default(),
        OutputFormat::Csv => format_csv_page(value, is_first_page),
        OutputFormat::Table => format_table_page(value, is_first_page),
        // Prefix every page with a YAML document separator so that the
        // concatenated stream is parseable as a multi-document YAML file.
        OutputFormat::Yaml => format!("---\n{}", format_yaml(value)),
        OutputFormat::Raw => serde_json::to_string(value).unwrap_or_default(),
        OutputFormat::Jsonl => format_jsonl(value),
        OutputFormat::Http => serde_json::to_string(value).unwrap_or_default(),
    }
}

/// Format a JSON value as JSONL (one compact JSON line per element).
///
/// For array values (or list-shaped API responses with an extractable data
/// array), each element is serialized as a single compact JSON line. For
/// non-array values, the entire value is serialized as one compact line.
fn format_jsonl(value: &Value) -> String {
    // Try to extract a data array from a list-shaped response.
    if let Some((_key, arr)) = extract_items(value) {
        return format_jsonl_array(arr);
    }
    // Top-level array.
    if let Value::Array(arr) = value {
        return format_jsonl_array(arr);
    }
    // Single object/scalar: one compact line.
    serde_json::to_string(value).unwrap_or_default()
}

/// Serialize each element as a compact JSON line, joined by newlines.
fn format_jsonl_array(arr: &[Value]) -> String {
    let mut out = String::new();
    for (i, item) in arr.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&serde_json::to_string(item).unwrap_or_default());
    }
    out
}

/// Extract a "data array" from a typical API list response.
/// APIs often return lists as `{ "collection": [...], "pagination": {...} }`
/// where the array key varies by resource type.
pub(crate) fn extract_items(value: &Value) -> Option<(&str, &Vec<Value>)> {
    list_field(value).filter(|(_, arr)| !arr.is_empty())
}

/// The array field of a list envelope, empty or not.
///
/// An object counts as an envelope only when exactly one of its fields is
/// an array. A record with several array fields (`{id, addresses: [...],
/// contacts: []}`) is a single resource, not a list of one of them.
pub(crate) fn list_field(value: &Value) -> Option<(&str, &Vec<Value>)> {
    let Value::Object(obj) = value else {
        return None;
    };
    let mut arrays = obj.iter().filter_map(|(key, val)| match val {
        Value::Array(arr)
            if !(key == "nextPageToken" || key == "kind" || key.starts_with('_')) =>
        {
            Some((key.as_str(), arr))
        }
        _ => None,
    });
    let first = arrays.next()?;
    arrays.next().is_none().then_some(first)
}

/// The rows at the operation's declared results path (`x-fern-pagination`
/// `results`): the array there in one page, or the rows of every page
/// when `value` holds the pages buffered by `--page-all`.
fn results_at<'a>(value: &'a Value, path: &str) -> Option<std::borrow::Cow<'a, Value>> {
    let pointer = format!("/{}", path.replace('.', "/"));
    let rows = |page: &'a Value| {
        page.is_object()
            .then(|| page.pointer(&pointer))
            .flatten()
            .filter(|v| v.is_array())
    };
    if let Some(rows) = rows(value) {
        return Some(std::borrow::Cow::Borrowed(rows));
    }
    let pages = value.as_array().filter(|p| !p.is_empty())?;
    let mut all = Vec::new();
    for page in pages {
        all.extend(rows(page)?.as_array()?.iter().cloned());
    }
    Some(std::borrow::Cow::Owned(Value::Array(all)))
}

fn format_table(value: &Value) -> String {
    format_table_page(value, true)
}

/// Render `value` as a key/value table regardless of its shape.
///
/// Objects are flattened like a single-object response, with one addition:
/// an array of `[name, value]` pairs (how request headers and query
/// parameters are modelled) is expanded into `key.name  value` rows instead
/// of being squashed into one comma-joined cell.
fn format_record_table(value: &Value) -> String {
    let Value::Object(obj) = value else {
        return format_table(value);
    };
    let flat = flatten_record(obj, "");
    let max_key_len = flat.iter().map(|(k, _)| k.len()).max().unwrap_or(0);
    let mut output = String::new();
    for (key, val_str) in &flat {
        let _ = writeln!(output, "{key:max_key_len$}  {val_str}");
    }
    output
}

fn flatten_record(obj: &serde_json::Map<String, Value>, prefix: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (key, val) in obj {
        let full_key = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        match val {
            Value::Object(nested) if !nested.is_empty() => {
                out.extend(flatten_record(nested, &full_key))
            }
            Value::Array(arr) if !arr.is_empty() => match as_name_value_pairs(arr) {
                Some(pairs) => out.extend(
                    pairs
                        .into_iter()
                        .map(|(name, value)| (format!("{full_key}.{name}"), value_to_cell(value))),
                ),
                None => out.push((full_key, value_to_cell(val))),
            },
            _ => out.push((full_key, value_to_cell(val))),
        }
    }
    out
}

/// `Some` when every element is a `[string, value]` pair.
fn as_name_value_pairs(arr: &[Value]) -> Option<Vec<(&str, &Value)>> {
    arr.iter()
        .map(|item| match item {
            Value::Array(pair) if pair.len() == 2 => pair[0].as_str().map(|name| (name, &pair[1])),
            _ => None,
        })
        .collect()
}

/// Recursively flatten a JSON object into `(dot.notation.key, string_value)` pairs.
///
/// Nested objects become `parent.child` key names so that `--format table` can
/// render them as individual columns instead of raw JSON blobs.
fn flatten_object(
    obj: &serde_json::Map<String, Value>,
    prefix: &str,
    skip_nulls: bool,
) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (key, val) in obj {
        if skip_nulls && val.is_null() {
            continue;
        }
        let full_key = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        match val {
            Value::Object(nested) => {
                out.extend(flatten_object(nested, &full_key, skip_nulls));
            }
            _ => {
                out.push((full_key, value_to_cell(val)));
            }
        }
    }
    out
}

/// Format as a text table, optionally omitting the header row.
///
/// Pass `emit_header = false` for continuation pages when using `--page-all`
/// so the combined terminal output doesn't repeat column names and separator
/// lines between pages.
fn format_table_page(value: &Value, emit_header: bool) -> String {
    format_table_styled(value, emit_header, TableStyle::detect(), None)
}

/// [`format_table_page`] laid out for `style`. `layout` is set for streamed
/// pages on a terminal: the first page with rows fixes the columns and widths
/// that later pages reuse.
fn format_table_styled(
    value: &Value,
    emit_header: bool,
    style: TableStyle,
    layout: Option<&mut Option<GenericLayout>>,
) -> String {
    // Try to extract a list of items from standard API response
    let items = extract_items(value);

    if let Some((_key, arr)) = items {
        format_array_as_table(arr, emit_header, style, layout)
    } else if let Value::Array(arr) = value {
        format_array_as_table(arr, emit_header, style, layout)
    } else if let Value::Object(obj) = value {
        // Single object: key/value table — flatten nested objects first.
        // Null fields would render as a key with no value, so they're skipped.
        let mut output = String::new();
        let flat = flatten_object(obj, "", true);
        let max_key_len = flat.iter().map(|(k, _)| k.len()).max().unwrap_or(0);
        let value_width = style
            .width
            .map(|w| w.saturating_sub(max_key_len + 2).max(1));
        for (key, val_str) in &flat {
            let key = style.header(&format!("{key:max_key_len$}"));
            let val = one_line(val_str);
            let val = match value_width {
                Some(w) => truncate(&val, w),
                None => val,
            };
            let _ = writeln!(output, "{key}  {val}");
        }
        output
    } else {
        value.to_string()
    }
}

fn format_array_as_table(
    arr: &[Value],
    emit_header: bool,
    style: TableStyle,
    layout: Option<&mut Option<GenericLayout>>,
) -> String {
    if arr.is_empty() {
        if matches!(layout, Some(Some(_))) {
            return String::new();
        }
        return "(empty)\n".to_string();
    }

    // Flatten each row so nested objects become dot-notation columns.
    let flat_rows: Vec<Vec<(String, String)>> = arr
        .iter()
        .map(|item| match item {
            Value::Object(obj) => flatten_object(obj, "", false),
            _ => vec![(String::new(), value_to_cell(item))],
        })
        .collect();

    // Collect all unique column names (preserving insertion order).
    let mut columns: Vec<String> = Vec::new();
    for row in &flat_rows {
        for (key, _) in row {
            if !columns.contains(key) {
                columns.push(key.clone());
            }
        }
    }

    // A later streamed page may omit a carried column; keep it as blank cells.
    if let Some(Some(carried)) = &layout {
        for (name, _) in &carried.shown {
            if !columns.contains(name) {
                columns.push(name.clone());
            }
        }
    }

    if columns.is_empty() {
        // Array of non-objects
        let mut output = String::new();
        for item in arr {
            let _ = writeln!(output, "{}", value_to_cell(item));
        }
        return output;
    }

    // One line per cell, looked up by row index then column name.
    let row_maps: Vec<std::collections::HashMap<&str, String>> = flat_rows
        .iter()
        .map(|pairs| {
            pairs
                .iter()
                .map(|(k, v)| (k.as_str(), one_line(v)))
                .collect()
        })
        .collect();
    let rows: Vec<Vec<&str>> = row_maps
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|col| row.get(col.as_str()).map_or("", String::as_str))
                .collect()
        })
        .collect();

    // Later streamed pages keep the first page's columns and widths.
    let (shown, emit_header): (Vec<(usize, usize)>, bool) = match layout {
        Some(Some(carried)) => (
            carried
                .shown
                .iter()
                .filter_map(|(name, w)| columns.iter().position(|c| c == name).map(|i| (i, *w)))
                .collect(),
            false,
        ),
        slot => {
            let shown = generic_layout(&columns, &rows, style);
            if let Some(slot) = slot {
                if style.width.is_some() {
                    *slot = Some(GenericLayout {
                        shown: shown
                            .iter()
                            .map(|&(i, w)| (columns[i].clone(), w))
                            .collect(),
                    });
                }
            }
            (shown, emit_header)
        }
    };

    let mut output = String::new();

    if emit_header {
        let header: Vec<String> = shown
            .iter()
            .map(|&(i, w)| format!("{:w$}", truncate(&columns[i], w)))
            .collect();
        let _ = writeln!(output, "{}", style.header(&header.join("  ")));
        let sep: Vec<String> = shown.iter().map(|&(_, w)| "─".repeat(w)).collect();
        let _ = writeln!(output, "{}", sep.join("  "));
        if shown.len() < columns.len() {
            crate::table_layout::print_note(&crate::table_layout::hidden_note(
                shown.len(),
                columns.len(),
                "Use --format json to see every field.",
            ));
        }
    }

    for row in &rows {
        let cells: Vec<String> = shown
            .iter()
            .map(|&(i, w)| format!("{:w$}", truncate(row[i], w)))
            .collect();
        let _ = writeln!(output, "{}", cells.join("  "));
    }

    output
}

/// Columns and widths a streamed generic table keeps after its first page.
#[derive(Debug, Clone)]
pub(crate) struct GenericLayout {
    shown: Vec<(String, usize)>,
}

/// Widest a generic column grows.
const GENERIC_MAX_WIDTH: usize = 60;

/// The generic columns to show, as `(index, width)` in display order. Piped
/// output shows every column in field order. On a terminal the columns are
/// fitted to its width and ordered by [`rank_generic_column`], so `id` and
/// `status` lead and links trail.
///
/// [`rank_generic_column`]: crate::table_layout::rank_generic_column
fn generic_layout(
    columns: &[String],
    rows: &[Vec<&str>],
    style: TableStyle,
) -> Vec<(usize, usize)> {
    let natural: Vec<usize> = columns
        .iter()
        .enumerate()
        .map(|(i, c)| {
            rows.iter()
                .map(|r| r[i].chars().count())
                .chain(std::iter::once(c.chars().count()))
                .max()
                .unwrap_or(0)
                .min(GENERIC_MAX_WIDTH)
        })
        .collect();
    let Some(available) = style.width else {
        return natural.into_iter().enumerate().collect();
    };
    let fits: Vec<ColumnFit> = columns
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let values: Vec<&str> = rows.iter().map(|r| r[i]).collect();
            let rank = crate::table_layout::rank_generic_column(c, &values);
            // Rank first, then field order. Identifiers are never shortened.
            let mut fit =
                ColumnFit::shrinkable(natural[i], c.chars().count(), rank * columns.len() + i);
            if rank == 0 {
                fit.min = natural[i];
            }
            fit
        })
        .collect();
    let widths = crate::table_layout::fit(&fits, available);
    let mut shown: Vec<(usize, usize)> = widths
        .iter()
        .enumerate()
        .filter_map(|(i, w)| w.map(|w| (i, w)))
        .collect();
    shown.sort_by_key(|&(i, _)| fits[i].rank);
    shown
}

fn format_yaml(value: &Value) -> String {
    let raw = json_to_yaml(value, 0);
    // The recursive serialiser prepends `\n` before each key/item so that
    // nested levels compose cleanly. At the top level we strip the leading
    // newline so the final output starts with content, not a blank line.
    raw.strip_prefix('\n').unwrap_or(&raw).to_string()
}

fn json_to_yaml(value: &Value, indent: usize) -> String {
    let prefix = "  ".repeat(indent);
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => {
            if s.contains('\n') {
                // Genuine multi-line content: block scalar is the most readable choice.
                format!(
                    "|\n{}",
                    s.lines()
                        .map(|l| format!("{prefix}  {l}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                )
            } else {
                // Single-line strings: always double-quote so that characters like
                // `#` (comment marker) and `:` (mapping indicator) are never
                // misinterpreted by YAML parsers.  Escape backslashes and double
                // quotes to keep the output valid.
                let escaped = s.replace('\\', "\\\\").replace('"', "\\\"");
                format!("\"{escaped}\"")
            }
        }
        Value::Array(arr) => {
            if arr.is_empty() {
                return "[]".to_string();
            }
            let mut out = String::new();
            let inner_prefix = "  ".repeat(indent + 1);
            for item in arr {
                let val_str = json_to_yaml(item, indent + 1);
                // Object/array values start with `\n` + indent; strip both so
                // the first key lands on the same line as the dash (standard
                // YAML block-sequence style). Subsequent lines keep their full
                // indent, which aligns them with the first key.
                let inline = val_str
                    .strip_prefix('\n')
                    .and_then(|s| s.strip_prefix(inner_prefix.as_str()))
                    .unwrap_or(&val_str);
                let _ = write!(out, "\n{prefix}- {inline}");
            }
            out
        }
        Value::Object(obj) => {
            if obj.is_empty() {
                return "{}".to_string();
            }
            let mut out = String::new();
            for (key, val) in obj {
                match val {
                    Value::Object(_) | Value::Array(_) => {
                        let val_str = json_to_yaml(val, indent + 1);
                        if val_str.starts_with('\n') {
                            // Multi-line: colon immediately before the newline
                            let _ = write!(out, "\n{prefix}{key}:{val_str}");
                        } else {
                            // Single-line (empty collection): standard space
                            let _ = write!(out, "\n{prefix}{key}: {val_str}");
                        }
                    }
                    _ => {
                        let val_str = json_to_yaml(val, indent);
                        let _ = write!(out, "\n{prefix}{key}: {val_str}");
                    }
                }
            }
            out
        }
    }
}

fn format_csv(value: &Value) -> String {
    format_csv_page(value, true)
}

/// Format as CSV, optionally omitting the header row.
///
/// Pass `emit_header = false` for all pages after the first when using
/// `--page-all`, so the combined output has a single header line.
fn format_csv_page(value: &Value, emit_header: bool) -> String {
    let items = extract_items(value);

    let arr = if let Some((_key, arr)) = items {
        arr.as_slice()
    } else if let Value::Array(arr) = value {
        arr.as_slice()
    } else {
        // Single value — just output it
        return value_to_cell(value);
    };

    if arr.is_empty() {
        return String::new();
    }

    // Array of non-objects
    if !arr.iter().any(|v| v.is_object()) {
        let mut output = String::new();
        for item in arr {
            if let Value::Array(inner) = item {
                let cells: Vec<String> = inner
                    .iter()
                    .map(|v| csv_escape(&value_to_cell(v)))
                    .collect();
                let _ = writeln!(output, "{}", cells.join(","));
            } else {
                let _ = writeln!(output, "{}", csv_escape(&value_to_cell(item)));
            }
        }
        return output;
    }

    // Collect columns
    let mut columns: Vec<String> = Vec::new();
    for item in arr {
        if let Value::Object(obj) = item {
            for key in obj.keys() {
                if !columns.contains(key) {
                    columns.push(key.clone());
                }
            }
        }
    }

    let mut output = String::new();

    // Header (omitted on continuation pages)
    if emit_header {
        let _ = writeln!(output, "{}", columns.join(","));
    }

    // Rows
    for item in arr {
        let cells: Vec<String> = columns
            .iter()
            .map(|col| {
                if let Value::Object(obj) = item {
                    csv_escape(&value_to_cell(obj.get(col).unwrap_or(&Value::Null)))
                } else {
                    String::new()
                }
            })
            .collect();
        let _ = writeln!(output, "{}", cells.join(","));
    }

    output
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub(crate) fn value_to_cell(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Array(arr) => {
            let items: Vec<String> = arr.iter().map(value_to_cell).collect();
            items.join(", ")
        }
        Value::Object(_) => serde_json::to_string(value).unwrap_or_default(),
    }
}

/// Apply a JMESPath expression to a `serde_json::Value`.
///
/// Converts the value to the `jmespath::Variable` domain, searches, then
/// converts the result back to `serde_json::Value`. Returns `Value::Null`
/// when the expression does not match anything in the input.
pub(crate) fn apply_jmespath(value: &Value, expr_str: &str) -> Result<Value, FormatError> {
    let expr = jmespath::compile(expr_str).map_err(|e| FormatError::InvalidQuery(e.to_string()))?;
    // Convert serde_json::Value → JSON string → jmespath::Variable.
    let json_str =
        serde_json::to_string(value).map_err(|e| FormatError::QueryEvaluation(e.to_string()))?;
    let data = jmespath::Variable::from_json(&json_str)
        .map_err(|e| FormatError::QueryEvaluation(e.to_string()))?;
    let result = expr
        .search(data)
        .map_err(|e| FormatError::QueryEvaluation(e.to_string()))?;
    // Convert jmespath::Variable → JSON string → serde_json::Value.
    let result_json =
        serde_json::to_string(&*result).map_err(|e| FormatError::QueryEvaluation(e.to_string()))?;
    serde_json::from_str(&result_json).map_err(|e| FormatError::QueryEvaluation(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_output_format_from_str() {
        assert_eq!(OutputFormat::from_str("json"), OutputFormat::Json);
        assert_eq!(OutputFormat::from_str("table"), OutputFormat::Table);
        assert_eq!(OutputFormat::from_str("yaml"), OutputFormat::Yaml);
        assert_eq!(OutputFormat::from_str("yml"), OutputFormat::Yaml);
        assert_eq!(OutputFormat::from_str("csv"), OutputFormat::Csv);
        assert_eq!(OutputFormat::from_str("unknown"), OutputFormat::Json);
    }

    #[test]
    fn test_output_format_parse_known() {
        assert_eq!(OutputFormat::parse("json"), Ok(OutputFormat::Json));
        assert_eq!(OutputFormat::parse("table"), Ok(OutputFormat::Table));
        assert_eq!(OutputFormat::parse("yaml"), Ok(OutputFormat::Yaml));
        assert_eq!(OutputFormat::parse("yml"), Ok(OutputFormat::Yaml));
        assert_eq!(OutputFormat::parse("csv"), Ok(OutputFormat::Csv));
        // Case-insensitive
        assert_eq!(OutputFormat::parse("JSON"), Ok(OutputFormat::Json));
        assert_eq!(OutputFormat::parse("TABLE"), Ok(OutputFormat::Table));
    }

    #[test]
    fn test_output_format_parse_unknown_returns_err() {
        assert!(OutputFormat::parse("bogus").is_err());
        assert_eq!(OutputFormat::parse("bogus").unwrap_err(), "bogus");
        assert!(OutputFormat::parse("").is_err());
    }

    #[test]
    fn test_format_json() {
        let val = json!({"name": "test"});
        let output = format_value(&val, &OutputFormat::Json);
        assert!(output.contains("\"name\""));
        assert!(output.contains("\"test\""));
    }

    #[test]
    fn test_format_table_array_of_objects() {
        let val = json!({
            "files": [
                {"id": "1", "name": "hello.txt"},
                {"id": "2", "name": "world.txt"}
            ]
        });
        let output = format_value(&val, &OutputFormat::Table);
        assert!(output.contains("id"));
        assert!(output.contains("name"));
        assert!(output.contains("hello.txt"));
        assert!(output.contains("world.txt"));
        // Check separator line
        assert!(output.contains("──"));
    }

    #[test]
    fn test_format_table_single_object() {
        let val = json!({"id": "abc", "name": "test"});
        let output = format_value(&val, &OutputFormat::Table);
        assert!(output.contains("id"));
        assert!(output.contains("abc"));
    }

    #[test]
    fn test_format_table_single_object_skips_null_fields() {
        let val = json!({
            "operationId": "op_1",
            "statusUrl": null,
            "links": {"self": "/x", "next": null}
        });
        let output = format_value(&val, &OutputFormat::Table);
        assert!(output.contains("op_1"));
        assert!(output.contains("links.self"));
        assert!(!output.contains("statusUrl"), "{output}");
        assert!(!output.contains("links.next"), "{output}");
    }

    #[test]
    fn emit_record_table_keeps_every_field_of_a_request_preview() {
        // Regression: a dry-run preview has a non-empty `headers` array, which
        // the list heuristic used to pick as "the items" — rendering a single
        // header row and dropping url/method/body.
        let val = json!({
            "dry_run": true,
            "url": "https://api.example.com/v1/Messages",
            "method": "GET",
            "query_params": [],
            "headers": [["Twilio-Api-Version", "2026-11-01.preview"]],
            "body": {},
            "auth": {"credentials": "resolved"},
        });
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Table,
            color_mode: ColorMode::Never,
            quiet: false,
            query: None,
        };
        let mut out = Vec::new();
        pipeline.emit_record(&mut out, &val).unwrap();
        let text = String::from_utf8(out).unwrap();
        for needle in [
            "dry_run",
            "https://api.example.com/v1/Messages",
            "method",
            "GET",
            "headers.Twilio-Api-Version  2026-11-01.preview",
            "auth.credentials",
            "resolved",
            "body",
        ] {
            assert!(text.contains(needle), "missing {needle:?} in:\n{text}");
        }
        assert!(
            !text.contains("---"),
            "record rendering must not emit a list header rule:\n{text}"
        );
    }

    #[test]
    fn emit_record_non_table_formats_are_unchanged() {
        let val = json!({"headers": [["X-A", "1"]], "url": "u"});
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Json,
            color_mode: ColorMode::Never,
            quiet: false,
            query: None,
        };
        let mut out = Vec::new();
        pipeline.emit_record(&mut out, &val).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            format!("{}\n", format_value(&val, &OutputFormat::Json))
        );
    }

    #[test]
    fn emit_record_respects_quiet_and_query() {
        let val = json!({"headers": [["X-A", "1"]], "url": "u"});
        let quiet = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Table,
            color_mode: ColorMode::Never,
            quiet: true,
            query: None,
        };
        let mut out = Vec::new();
        quiet.emit_record(&mut out, &val).unwrap();
        assert!(out.is_empty());

        let queried = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Table,
            color_mode: ColorMode::Never,
            quiet: false,
            query: Some("url".to_string()),
        };
        let mut out = Vec::new();
        queried.emit_record(&mut out, &val).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains('u'), "{text}");
        assert!(!text.contains("X-A"), "{text}");
    }

    #[test]
    fn test_format_table_nested_object_flattened() {
        // Nested objects should become dot-notation columns, not raw JSON blobs.
        let val = json!({
            "user": {
                "displayName": "Alice",
                "emailAddress": "alice@example.com"
            },
            "storageQuota": {
                "limit": "1000",
                "usage": "500"
            }
        });
        let output = format_value(&val, &OutputFormat::Table);
        // Should contain dot-notation keys
        assert!(
            output.contains("user.displayName"),
            "expected flattened key in output:\n{output}"
        );
        assert!(
            output.contains("user.emailAddress"),
            "expected flattened key in output:\n{output}"
        );
        assert!(
            output.contains("Alice"),
            "expected value in output:\n{output}"
        );
        // Should NOT contain raw JSON blobs
        assert!(
            !output.contains("{\"displayName"),
            "should not have raw JSON blob:\n{output}"
        );
    }

    #[test]
    fn test_format_table_nested_objects_in_array() {
        let val = json!([
            {"id": "1", "owner": {"name": "Alice"}},
            {"id": "2", "owner": {"name": "Bob"}}
        ]);
        let output = format_value(&val, &OutputFormat::Table);
        assert!(
            output.contains("owner.name"),
            "expected flattened column:\n{output}"
        );
        assert!(output.contains("Alice"), "expected value:\n{output}");
        assert!(output.contains("Bob"), "expected value:\n{output}");
    }

    #[test]
    fn test_format_table_multibyte_truncation_does_not_panic() {
        // Column width cap is 60 chars, so a long string with multi-byte chars
        // must be safely truncated without a byte-boundary panic.
        let long_emoji = "😀".repeat(70); // each emoji is 4 bytes
        let val = json!([{"col": long_emoji}]);
        // Should not panic
        let output = format_value(&val, &OutputFormat::Table);
        assert!(output.contains("col"), "column name must appear:\n{output}");
    }

    #[test]
    fn test_format_table_multibyte_exact_boundary() {
        // Multi-byte chars at various positions must not panic or produce garbled output.
        let val = json!([{"name": "café résumé naïve"}]);
        let output = format_value(&val, &OutputFormat::Table);
        assert!(output.contains("name"), "column must appear:\n{output}");
    }

    #[test]
    fn test_format_csv() {
        let val = json!({
            "files": [
                {"id": "1", "name": "hello"},
                {"id": "2", "name": "world"}
            ]
        });
        let output = format_value(&val, &OutputFormat::Csv);
        assert!(output.contains("id,name"));
        assert!(output.contains("1,hello"));
        assert!(output.contains("2,world"));
    }

    #[test]
    fn test_format_csv_array_of_arrays() {
        // Sheets API returns {"values": [["col1","col2"], ["a","b"]]}
        let val = json!({
            "values": [
                ["Student Name", "Gender", "Class Level"],
                ["Alexandra", "Female", "4. Senior"],
                ["Andrew", "Male", "1. Freshman"]
            ]
        });
        let output = format_value(&val, &OutputFormat::Csv);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines[0], "Student Name,Gender,Class Level");
        assert_eq!(lines[1], "Alexandra,Female,4. Senior");
        assert_eq!(lines[2], "Andrew,Male,1. Freshman");
    }

    #[test]
    fn test_format_csv_flat_scalars() {
        // Flat array of non-object, non-array values → one value per line
        let val = json!(["apple", "banana", "cherry"]);
        let output = format_value(&val, &OutputFormat::Csv);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "apple");
        assert_eq!(lines[1], "banana");
        assert_eq!(lines[2], "cherry");
    }

    #[test]
    fn test_format_csv_flat_scalars_with_escaping() {
        // Scalars that contain commas/quotes must be CSV-escaped
        let val = json!(["plain", "has,comma", "has\"quote"]);
        let output = format_value(&val, &OutputFormat::Csv);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "plain");
        assert_eq!(lines[1], "\"has,comma\"");
        assert_eq!(lines[2], "\"has\"\"quote\"");
    }

    #[test]
    fn test_format_csv_escape() {
        assert_eq!(csv_escape("simple"), "simple");
        assert_eq!(csv_escape("has,comma"), "\"has,comma\"");
        assert_eq!(csv_escape("has\"quote"), "\"has\"\"quote\"");
    }

    #[test]
    fn test_format_yaml() {
        let val = json!({"name": "test", "count": 42});
        let output = format_value(&val, &OutputFormat::Yaml);
        assert!(output.contains("name: \"test\""));
        assert!(output.contains("count: 42"));
    }

    #[test]
    fn test_format_table_empty_array() {
        let val = json!({"files": []});
        // No items to extract, falls back to single-object table
        let output = format_value(&val, &OutputFormat::Table);
        assert!(output.contains("files"));
    }

    #[test]
    fn test_extract_items() {
        let val = json!({"files": [{"id": "1"}], "nextPageToken": "abc"});
        let (key, items) = extract_items(&val).unwrap();
        assert_eq!(key, "files");
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn test_extract_items_skips_records_with_several_array_fields() {
        let val = json!({"id": "1", "addresses": [{"city": "SF"}], "contacts": []});
        assert!(extract_items(&val).is_none());
    }

    #[test]
    fn table_shows_a_record_with_several_array_fields_as_a_record() {
        let val = json!({
            "id": "lead_123",
            "display_name": "Acme",
            "addresses": [{"city": "San Francisco", "country": "US"}],
            "contacts": []
        });
        let output = format_value(&val, &OutputFormat::Table);
        assert!(output.contains("lead_123"), "{output}");
        assert!(output.contains("display_name"), "{output}");
        assert!(output.contains("addresses"), "{output}");
    }

    #[test]
    fn list_path_picks_the_declared_results_array() {
        let mut pipeline = OutputPipeline::from_matches(&matches_for(&["t", "--format", "table"]), "t")
            .unwrap()
            .with_list_path(Some("page.data".to_string()));
        let val = json!({
            "page": {"data": [{"id": "row_a"}, {"id": "row_b"}]},
            "warnings": [{"code": "slow"}]
        });
        let output = pipeline.render(&val, false, true);
        assert!(output.contains("row_a") && output.contains("row_b"), "{output}");
        assert!(!output.contains("slow"), "{output}");
        pipeline.format = OutputFormat::Json;
        assert!(pipeline.render(&val, false, true).contains("slow"));
    }

    #[test]
    fn list_path_feeds_properties_in_json() {
        let mut pipeline = OutputPipeline::from_matches(&matches_for(&["t", "--format", "json"]), "t")
            .unwrap()
            .with_list_path(Some("data".to_string()));
        pipeline.projection =
            Some(vec![serde_json::from_value(json!({"header": "sid", "path": "sid"})).unwrap()]);
        let page = json!({"data": [{"sid": "row_a"}], "warnings": [{"code": "slow"}]});
        let output = pipeline.render(&page, false, true);
        assert!(output.contains("row_a"), "{output}");
    }

    #[test]
    fn record_pipeline_renders_an_object_with_one_array_as_a_record() {
        let val = json!({
            "id": "pipe_123",
            "name": "Sales",
            "statuses": [{"id": "stat_1", "label": "Active"}, {"id": "stat_2", "label": "Won"}]
        });
        let render = |format: &str, record: bool| {
            OutputPipeline::from_matches(&matches_for(&["t", "--format", format]), "t")
                .unwrap()
                .with_record(record)
                .render(&val, false, true)
        };
        assert!(!render("table", false).contains("pipe_123"));
        let table = render("table", true);
        assert!(table.contains("pipe_123") && table.contains("Sales") && table.contains("statuses"), "{table}");
        let csv = render("csv", true);
        assert_eq!(csv.lines().count(), 2, "{csv}");
        assert!(csv.starts_with("id,name,statuses"), "{csv}");
        assert_eq!(render("jsonl", true), serde_json::to_string(&val).unwrap());
        let rows = render("table", true);
        assert!(!rows.contains("stat_2  Won"), "{rows}");
        let array = json!([{"id": "a"}, {"id": "b"}]);
        let list = OutputPipeline::from_matches(&matches_for(&["t", "--format", "jsonl"]), "t")
            .unwrap()
            .with_record(true)
            .render(&array, false, true);
        assert_eq!(list.lines().count(), 2, "{list}");
    }

    #[test]
    fn list_path_is_ignored_after_query() {
        let mut pipeline = OutputPipeline::from_matches(&matches_for(&["t", "--format", "jsonl"]), "t")
            .unwrap()
            .with_list_path(Some("data".to_string()));
        pipeline.query = Some("data".to_string());
        let selected = json!([{"id": "row_a", "data": [{"nested": "x"}]}]);
        let output = pipeline.render(&selected, false, true);
        assert!(output.contains("row_a"), "{output}");
    }

    #[test]
    fn list_path_collects_rows_from_buffered_pages() {
        let pipeline = OutputPipeline::from_matches(&matches_for(&["t", "--format", "jsonl"]), "t")
            .unwrap()
            .with_list_path(Some("data".to_string()));
        let pages = json!([
            {"data": [{"id": "row_a"}], "warnings": []},
            {"data": [{"id": "row_b"}], "warnings": []}
        ]);
        let output = pipeline.render(&pages, false, true);
        assert_eq!(output.lines().count(), 2, "{output}");
        assert!(!output.contains("warnings"), "{output}");
    }

    #[test]
    fn test_extract_items_none() {
        let val = json!({"status": "ok"});
        assert!(extract_items(&val).is_none());
    }

    // --- YAML block-scalar regression tests ---

    #[test]
    fn test_format_yaml_hash_in_string_is_quoted_not_block() {
        // `drive#file` contains `#` which is a YAML comment marker; the
        // serialiser must quote it rather than emit a block scalar.
        let val = json!({"kind": "drive#file", "id": "123"});
        let output = format_value(&val, &OutputFormat::Yaml);
        // Must be a double-quoted string, not a block scalar (`|`).
        assert!(
            output.contains("kind: \"drive#file\""),
            "expected double-quoted kind, got:\n{output}"
        );
        assert!(
            !output.contains("kind: |"),
            "kind must not use block scalar, got:\n{output}"
        );
    }

    #[test]
    fn test_format_yaml_colon_in_string_is_quoted() {
        let val = json!({"url": "https://example.com/path"});
        let output = format_value(&val, &OutputFormat::Yaml);
        assert!(
            output.contains("url: \"https://example.com/path\""),
            "expected double-quoted url, got:\n{output}"
        );
        assert!(!output.contains("url: |"), "url must not use block scalar");
    }

    #[test]
    fn test_format_yaml_multiline_still_uses_block() {
        let val = json!({"body": "line one\nline two"});
        let output = format_value(&val, &OutputFormat::Yaml);
        // Multi-line content should still use block scalar.
        assert!(
            output.contains("body: |"),
            "multiline string must use block scalar, got:\n{output}"
        );
    }

    #[test]
    fn test_format_yaml_no_leading_blank_line() {
        let val = json!({"name": "test", "count": 42});
        let output = format_value(&val, &OutputFormat::Yaml);
        assert!(
            !output.starts_with('\n'),
            "YAML output must not start with a blank line, got:\n{output}"
        );
        assert!(
            output.starts_with("name:") || output.starts_with("count:"),
            "YAML output must start with a key, got:\n{output}"
        );
    }

    #[test]
    fn test_format_yaml_empty_array_has_space() {
        let val = json!({"items": [], "name": "test"});
        let output = format_value(&val, &OutputFormat::Yaml);
        assert!(
            output.contains("items: []"),
            "empty array must have a space after colon, got:\n{output}"
        );
        assert!(
            !output.contains("items:[]"),
            "must not produce 'key:[]' without space, got:\n{output}"
        );
    }

    #[test]
    fn test_format_yaml_empty_object_has_space() {
        let val = json!({"metadata": {}, "id": "1"});
        let output = format_value(&val, &OutputFormat::Yaml);
        assert!(
            output.contains("metadata: {}"),
            "empty object must have a space after colon, got:\n{output}"
        );
    }

    #[test]
    fn test_format_yaml_nested_object() {
        let val = json!({"user": {"name": "Alice", "age": 30}});
        let output = format_value(&val, &OutputFormat::Yaml);
        assert!(
            output.contains("user:"),
            "nested object key must appear, got:\n{output}"
        );
        assert!(
            output.contains("  name: \"Alice\""),
            "nested key must be indented, got:\n{output}"
        );
        assert!(
            output.contains("  age: 30"),
            "nested numeric value must be indented, got:\n{output}"
        );
    }

    #[test]
    fn test_format_yaml_nested_array() {
        let val = json!({"tags": ["alpha", "beta"]});
        let output = format_value(&val, &OutputFormat::Yaml);
        assert!(
            output.contains("tags:"),
            "array key must appear, got:\n{output}"
        );
        assert!(
            output.contains("- \"alpha\""),
            "array items must use dash notation, got:\n{output}"
        );
        assert!(
            output.contains("- \"beta\""),
            "array items must use dash notation, got:\n{output}"
        );
    }

    #[test]
    fn test_format_yaml_array_of_objects() {
        let val = json!([
            {"id": "1", "name": "foo"},
            {"id": "2", "name": "bar"}
        ]);
        let output = format_value(&val, &OutputFormat::Yaml);
        assert!(
            output.contains("- id: \"1\""),
            "array items must use dash + key, got:\n{output}"
        );
    }

    #[test]
    fn test_format_yaml_top_level_array() {
        let val = json!(["one", "two", "three"]);
        let output = format_value(&val, &OutputFormat::Yaml);
        assert!(
            output.starts_with("- \"one\""),
            "top-level array must start with dash, got:\n{output}"
        );
    }

    #[test]
    fn test_format_yaml_null_bool_number() {
        let val = json!({"n": null, "b": true, "i": 42, "f": 3.14});
        let output = format_value(&val, &OutputFormat::Yaml);
        assert!(output.contains("n: null"), "null, got:\n{output}");
        assert!(output.contains("b: true"), "bool, got:\n{output}");
        assert!(output.contains("i: 42"), "int, got:\n{output}");
        assert!(output.contains("f: 3.14"), "float, got:\n{output}");
    }

    // --- Paginated format tests ---

    #[test]
    fn test_format_value_paginated_csv_first_page_has_header() {
        let val = json!({
            "files": [
                {"id": "1", "name": "a.txt"},
                {"id": "2", "name": "b.txt"}
            ]
        });
        let output = format_value_paginated(&val, &OutputFormat::Csv, true);
        let lines: Vec<&str> = output.lines().collect();
        assert_eq!(lines[0], "id,name", "first page must start with header");
        assert_eq!(lines[1], "1,a.txt");
    }

    #[test]
    fn test_format_value_paginated_csv_continuation_no_header() {
        let val = json!({
            "files": [
                {"id": "3", "name": "c.txt"}
            ]
        });
        let output = format_value_paginated(&val, &OutputFormat::Csv, false);
        let lines: Vec<&str> = output.lines().collect();
        // The first (and only) line must be a data row, not the header.
        assert_eq!(lines[0], "3,c.txt", "continuation page must have no header");
        assert!(
            !output.contains("id,name"),
            "header must be absent on continuation pages"
        );
    }

    #[test]
    fn test_format_value_paginated_table_first_page_has_header() {
        let val = json!({
            "items": [
                {"id": "1", "name": "foo"}
            ]
        });
        let output = format_value_paginated(&val, &OutputFormat::Table, true);
        assert!(
            output.contains("id"),
            "table header must appear on first page"
        );
        assert!(output.contains("──"), "separator must appear on first page");
    }

    #[test]
    fn test_format_value_paginated_table_continuation_no_header() {
        let val = json!({
            "items": [
                {"id": "2", "name": "bar"}
            ]
        });
        let output = format_value_paginated(&val, &OutputFormat::Table, false);
        assert!(output.contains("bar"), "data row must be present");
        assert!(
            !output.contains("──"),
            "separator must be absent on continuation pages"
        );
    }

    #[test]
    fn test_format_value_paginated_yaml_has_document_separator() {
        let val = json!({"files": [{"id": "1", "name": "foo"}]});
        let first = format_value_paginated(&val, &OutputFormat::Yaml, true);
        let second = format_value_paginated(&val, &OutputFormat::Yaml, false);
        assert!(
            first.starts_with("---\n"),
            "first YAML page must start with ---"
        );
        assert!(
            second.starts_with("---\n"),
            "continuation YAML pages must also start with ---"
        );
    }

    // -----------------------------------------------------------------------
    // OutputPipeline (Step 1: abstraction only — format + color_mode)
    // -----------------------------------------------------------------------

    fn matches_for(args: &[&str]) -> clap::ArgMatches {
        clap::Command::new("test")
            .arg(clap::Arg::new("format").long("format").value_name("FORMAT"))
            .try_get_matches_from(args)
            .expect("clap parse should succeed in tests")
    }

    #[test]
    fn pipeline_from_matches_reads_explicit_format() {
        // An explicit `--format` flag is honored regardless of TTY / env.
        let matches = matches_for(&["test", "--format", "yaml"]);
        let pipeline = OutputPipeline::from_matches(&matches, "test").unwrap();
        assert_eq!(pipeline.format, OutputFormat::Yaml);
        assert_eq!(pipeline.color_mode, ColorMode::Auto);
    }

    #[test]
    fn pipeline_from_matches_rejects_unknown_format() {
        let matches = matches_for(&["test", "--format", "garbage"]);
        let err = OutputPipeline::from_matches(&matches, "test").unwrap_err();
        assert!(
            matches!(err, FormatError::UnknownFormat(ref s) if s == "garbage"),
            "expected UnknownFormat, got: {err:?}",
        );
    }

    // -----------------------------------------------------------------------
    // Default-format precedence: flag > <NAME>_OUTPUT env > TTY-aware default
    // -----------------------------------------------------------------------

    #[test]
    fn is_machine_readable_covers_structured_formats_only() {
        for f in [OutputFormat::Json, OutputFormat::Jsonl, OutputFormat::Yaml] {
            assert!(f.is_machine_readable(), "{f:?} should be machine-readable");
        }
        // Raw/Http hand back the server's bytes — our envelope would corrupt them.
        for f in [
            OutputFormat::Table,
            OutputFormat::Csv,
            OutputFormat::Raw,
            OutputFormat::Http,
        ] {
            assert!(!f.is_machine_readable(), "{f:?} should be human-side");
        }
    }

    #[test]
    fn explicit_format_arg_reads_both_spellings() {
        let split = vec![
            "users".to_string(),
            "--format".to_string(),
            "yaml".to_string(),
        ];
        assert_eq!(explicit_format_arg(&split).as_deref(), Some("yaml"));
        let joined = vec!["--format=csv".to_string()];
        assert_eq!(explicit_format_arg(&joined).as_deref(), Some("csv"));
        assert!(explicit_format_arg(&["users".to_string()]).is_none());
        // A trailing `--format` with no value must not panic.
        assert!(explicit_format_arg(&["--format".to_string()]).is_none());
    }

    #[test]
    fn resolve_format_from_raw_args_honors_human_shorthand() {
        // `--human` sits at the same precedence rung as `--format`, so a caller
        // can force the interactive rendering without naming a format.
        assert_eq!(
            resolve_format_from_raw_args(&["users".to_string(), "--human".to_string()], "my-cli"),
            OutputFormat::Table
        );
        // An explicit --format still outranks it (clap rejects the combination
        // before this runs; the pre-clap error path must not disagree).
        assert_eq!(
            resolve_format_from_raw_args(
                &["--human".to_string(), "--format=yaml".to_string()],
                "my-cli"
            ),
            OutputFormat::Yaml
        );
    }

    #[test]
    fn resolve_format_from_raw_args_leaves_json_body_flag_alone() {
        // `--json` is the request-body flag on every endpoint that has a body;
        // treating it as an output format would make sending a body silently
        // pin the rendering too. With stdout not a terminal under test, the
        // TTY-aware default applies either way — what matters is that the flag
        // itself carries no format meaning.
        assert_eq!(
            resolve_format_from_raw_args(
                &[
                    "users".to_string(),
                    "create".to_string(),
                    "--json".to_string(),
                    "{\"name\":\"Ada\"}".to_string(),
                    "--human".to_string(),
                ],
                "my-cli"
            ),
            OutputFormat::Table
        );
    }

    #[test]
    fn resolve_format_from_raw_args_ignores_args_after_separator() {
        // `mycli run -- --format=table` forwards the flag to the invoked
        // command; it must not flip our error representation.
        assert_eq!(
            args_before_separator(&[
                "run".to_string(),
                "--".to_string(),
                "--format=table".to_string()
            ]),
            &["run".to_string()]
        );
        assert_eq!(
            explicit_format_arg(args_before_separator(&[
                "run".to_string(),
                "--".to_string(),
                "--format=table".to_string(),
            ])),
            None
        );
    }

    #[test]
    fn explicit_machine_format_requires_an_actual_flag() {
        // Gates behaviour changes (`--help` -> operation catalog), so a plain
        // pipe must not qualify: `<cli> --help | less` has to keep showing help.
        assert!(explicit_machine_format(&["--format=json".to_string()]));
        assert!(explicit_machine_format(&[
            "--format".to_string(),
            "yaml".to_string()
        ]));
        assert!(!explicit_machine_format(&["--format=table".to_string()]));
        assert!(!explicit_machine_format(&["--help".to_string()]));
        assert!(!explicit_machine_format(&["--format=nonsense".to_string()]));
        // After `--` the flag belongs to the invoked command, not to us.
        assert!(!explicit_machine_format(&[
            "run".to_string(),
            "--".to_string(),
            "--format=json".to_string()
        ]));
    }

    #[test]
    fn resolve_format_from_raw_args_prefers_explicit_flag() {
        // Explicit flag beats env and TTY state, so an agent can always pin JSON.
        let args = vec!["--format".to_string(), "json".to_string()];
        assert_eq!(
            resolve_format_from_raw_args(&args, "my-cli"),
            OutputFormat::Json
        );
        let args = vec!["--format=table".to_string()];
        assert_eq!(
            resolve_format_from_raw_args(&args, "my-cli"),
            OutputFormat::Table
        );
    }

    #[test]
    fn resolve_default_format_no_env_piped_is_json() {
        // No env override + non-terminal stdout (piped/redirected) → JSON.
        assert_eq!(resolve_default_format(None, false), OutputFormat::Json);
    }

    #[test]
    fn resolve_default_format_no_env_terminal_is_table() {
        // No env override + interactive terminal → table.
        assert_eq!(resolve_default_format(None, true), OutputFormat::Table);
    }

    #[test]
    fn resolve_default_format_valid_env_wins_over_tty_default() {
        // A valid env value beats the TTY-aware default in both directions.
        assert_eq!(
            resolve_default_format(Some("yaml"), true),
            OutputFormat::Yaml,
        );
        assert_eq!(
            resolve_default_format(Some("csv"), false),
            OutputFormat::Csv,
        );
    }

    #[test]
    fn resolve_default_format_env_is_case_insensitive() {
        assert_eq!(
            resolve_default_format(Some("TABLE"), false),
            OutputFormat::Table,
        );
    }

    #[test]
    fn resolve_default_format_invalid_env_falls_back_to_tty_default() {
        // A bogus env value is ignored — the TTY-aware default applies.
        assert_eq!(
            resolve_default_format(Some("garbage"), false),
            OutputFormat::Json,
        );
        assert_eq!(
            resolve_default_format(Some("garbage"), true),
            OutputFormat::Table,
        );
    }

    #[test]
    fn resolve_default_format_empty_env_falls_back_to_tty_default() {
        // An empty env value parses as unknown → TTY default.
        assert_eq!(resolve_default_format(Some(""), false), OutputFormat::Json);
    }

    #[test]
    fn pipeline_from_matches_explicit_flag_beats_env() {
        // Flag (step 1) wins even when <NAME>_OUTPUT (step 2) is set.
        std::env::set_var("FMTTEST_FLAGWINS_OUTPUT", "csv");
        let matches = matches_for(&["test", "--format", "yaml"]);
        let pipeline = OutputPipeline::from_matches(&matches, "fmttest-flagwins").unwrap();
        std::env::remove_var("FMTTEST_FLAGWINS_OUTPUT");
        assert_eq!(pipeline.format, OutputFormat::Yaml);
    }

    #[test]
    fn pipeline_from_matches_env_var_name_mirrors_logging_convention() {
        // `<NAME>_OUTPUT` uppercases the binary name and maps `-` → `_`,
        // matching the `<NAME>_LOG` convention. No flag → env is consulted.
        std::env::set_var("MY_CLI_OUTPUT", "yaml");
        let matches = matches_for(&["test"]);
        let pipeline = OutputPipeline::from_matches(&matches, "my-cli").unwrap();
        std::env::remove_var("MY_CLI_OUTPUT");
        assert_eq!(pipeline.format, OutputFormat::Yaml);
    }

    #[test]
    fn pipeline_emit_single_page_json_is_pretty_with_trailing_newline() {
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Json,
            color_mode: ColorMode::Never,
            quiet: false,
            query: None,
        };
        let val = json!({"name": "test", "n": 1});
        let mut buf: Vec<u8> = Vec::new();
        pipeline.emit(&mut buf, &val, false, true).unwrap();
        let s = String::from_utf8(buf).unwrap();
        // pretty JSON spans multiple lines
        assert!(
            s.contains("\"name\": \"test\""),
            "expected pretty JSON, got: {s}"
        );
        assert!(s.contains('\n'), "expected indented (multi-line) JSON");
        assert!(s.ends_with('\n'), "expected trailing newline");
    }

    #[test]
    fn pipeline_emit_paginated_json_is_compact_one_line() {
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Json,
            color_mode: ColorMode::Never,
            quiet: false,
            query: None,
        };
        let val = json!({"name": "test", "n": 1});
        let mut buf: Vec<u8> = Vec::new();
        pipeline.emit(&mut buf, &val, true, true).unwrap();
        let s = String::from_utf8(buf).unwrap();
        // compact form: exactly one newline (the trailing one); no pretty
        // indentation; suitable for NDJSON.
        let body = s.strip_suffix('\n').expect("trailing newline");
        assert!(
            !body.contains('\n'),
            "expected single-line NDJSON, got: {s}"
        );
        assert!(!body.contains("  "), "expected no indentation, got: {s}");
        assert!(
            body.contains("\"name\":\"test\""),
            "expected compact JSON, got: {s}"
        );
    }

    #[test]
    fn pipeline_emit_quiet_suppresses_output() {
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Json,
            color_mode: ColorMode::Never,
            quiet: true,
            query: None,
        };
        let val = json!({"name": "test"});
        let mut buf: Vec<u8> = Vec::new();
        pipeline.emit(&mut buf, &val, false, true).unwrap();
        assert!(buf.is_empty(), "quiet mode should suppress all output");
    }

    #[test]
    fn apply_jmespath_extracts_nested_field() {
        let val = json!({"foo": {"bar": "hello"}});
        let result = apply_jmespath(&val, "foo.bar").unwrap();
        assert_eq!(result, json!("hello"));
    }

    #[test]
    fn apply_jmespath_returns_null_for_missing_path() {
        let val = json!({"foo": "bar"});
        let result = apply_jmespath(&val, "nonexistent").unwrap();
        assert_eq!(result, Value::Null);
    }

    #[test]
    fn apply_jmespath_array_filter() {
        let val = json!({"items": [{"name": "a", "active": true}, {"name": "b", "active": false}]});
        let result = apply_jmespath(&val, "items[?active].name").unwrap();
        assert_eq!(result, json!(["a"]));
    }

    #[test]
    fn apply_jmespath_invalid_expression() {
        let val = json!({});
        let result = apply_jmespath(&val, "[");
        assert!(result.is_err());
    }

    #[test]
    fn pipeline_emit_with_query_projects_value() {
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Json,
            color_mode: ColorMode::Never,
            quiet: false,
            query: Some("name".to_string()),
        };
        let val = json!({"name": "test", "extra": 123});
        let mut buf: Vec<u8> = Vec::new();
        pipeline.emit(&mut buf, &val, false, true).unwrap();
        let s = String::from_utf8(buf).unwrap();
        assert!(s.contains("\"test\""), "expected projected value, got: {s}");
        assert!(
            !s.contains("extra"),
            "should not contain non-projected fields"
        );
    }

    #[test]
    fn pipeline_apply_query_streaming_suppresses_null() {
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Json,
            color_mode: ColorMode::Never,
            quiet: false,
            query: Some("nonexistent".to_string()),
        };
        let val = json!({"foo": "bar"});
        let result = pipeline.apply_query_streaming(&val).unwrap();
        assert!(
            result.is_none(),
            "null projection should be suppressed in streaming"
        );
    }

    #[test]
    fn pipeline_apply_query_streaming_passes_non_null() {
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Json,
            color_mode: ColorMode::Never,
            quiet: false,
            query: Some("foo".to_string()),
        };
        let val = json!({"foo": "bar"});
        let result = pipeline.apply_query_streaming(&val).unwrap();
        assert_eq!(result, Some(json!("bar")));
    }

    // -----------------------------------------------------------------------
    // Raw format
    // -----------------------------------------------------------------------

    #[test]
    fn parse_raw_format() {
        assert_eq!(OutputFormat::parse("raw"), Ok(OutputFormat::Raw));
        assert_eq!(OutputFormat::parse("RAW"), Ok(OutputFormat::Raw));
        assert_eq!(OutputFormat::parse("Raw"), Ok(OutputFormat::Raw));
    }

    #[test]
    fn is_raw_returns_true_for_raw_format() {
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Raw,
            color_mode: ColorMode::Never,
            quiet: false,
            query: None,
        };
        assert!(pipeline.is_raw());
    }

    #[test]
    fn is_raw_returns_false_for_other_formats() {
        for fmt in [
            OutputFormat::Json,
            OutputFormat::Table,
            OutputFormat::Yaml,
            OutputFormat::Csv,
            OutputFormat::Jsonl,
            OutputFormat::Http,
        ] {
            let pipeline = OutputPipeline {
                table_columns: None,
                table_page_widths: Default::default(),
                confirmation: None,
                projection: None,
                list_path: None,
                record: false,
                format: fmt,
                color_mode: ColorMode::Never,
                quiet: false,
                query: None,
            };
            assert!(!pipeline.is_raw());
        }
    }

    #[test]
    fn resolve_default_format_env_raw() {
        assert_eq!(
            resolve_default_format(Some("raw"), false),
            OutputFormat::Raw
        );
    }

    #[test]
    fn pipeline_from_matches_explicit_raw_flag() {
        let matches = matches_for(&["test", "--format", "raw"]);
        let pipeline = OutputPipeline::from_matches(&matches, "test").unwrap();
        assert_eq!(pipeline.format, OutputFormat::Raw);
    }

    #[test]
    fn format_value_raw_fallback_is_compact_json() {
        let val = json!({"name": "test", "n": 1});
        let out = format_value(&val, &OutputFormat::Raw);
        assert!(!out.contains('\n'), "raw fallback should be compact JSON");
        assert!(out.contains("\"name\":\"test\""));
    }

    #[test]
    fn format_value_paginated_raw_fallback_is_compact_json() {
        let val = json!({"items": [1, 2]});
        let first = format_value_paginated(&val, &OutputFormat::Raw, true);
        let second = format_value_paginated(&val, &OutputFormat::Raw, false);
        assert!(!first.contains('\n'));
        assert_eq!(
            first, second,
            "raw paginated fallback ignores is_first_page"
        );
    }

    // -----------------------------------------------------------------------
    // JSONL format
    // -----------------------------------------------------------------------

    #[test]
    fn parse_jsonl_format() {
        assert_eq!(OutputFormat::parse("jsonl"), Ok(OutputFormat::Jsonl));
        assert_eq!(OutputFormat::parse("JSONL"), Ok(OutputFormat::Jsonl));
        assert_eq!(OutputFormat::parse("Jsonl"), Ok(OutputFormat::Jsonl));
        assert_eq!(OutputFormat::parse("ndjson"), Ok(OutputFormat::Jsonl));
        assert_eq!(OutputFormat::parse("NDJSON"), Ok(OutputFormat::Jsonl));
    }

    #[test]
    fn jsonl_single_object_is_compact_one_line() {
        let val = json!({"name": "test", "n": 1});
        let out = format_value(&val, &OutputFormat::Jsonl);
        assert!(
            !out.contains('\n'),
            "single object should be one line, got: {out}"
        );
        assert!(out.contains("\"name\":\"test\""), "should be compact JSON");
    }

    #[test]
    fn jsonl_top_level_array_flattened() {
        let val = json!([{"id": 1}, {"id": 2}, {"id": 3}]);
        let out = format_value(&val, &OutputFormat::Jsonl);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(
            lines.len(),
            3,
            "each array element on its own line, got: {out}"
        );
        assert_eq!(lines[0], r#"{"id":1}"#);
        assert_eq!(lines[1], r#"{"id":2}"#);
        assert_eq!(lines[2], r#"{"id":3}"#);
    }

    #[test]
    fn jsonl_list_response_extracts_and_flattens_data_array() {
        let val = json!({
            "items": [{"id": "a"}, {"id": "b"}],
            "nextPageToken": "abc"
        });
        let out = format_value(&val, &OutputFormat::Jsonl);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(
            lines.len(),
            2,
            "should flatten extracted data array, got: {out}"
        );
        assert_eq!(lines[0], r#"{"id":"a"}"#);
        assert_eq!(lines[1], r#"{"id":"b"}"#);
    }

    #[test]
    fn jsonl_empty_array_is_empty_string() {
        let val = json!([]);
        let out = format_value(&val, &OutputFormat::Jsonl);
        assert!(
            out.is_empty(),
            "empty array should produce empty string, got: {out}"
        );
    }

    #[test]
    fn jsonl_scalar_value() {
        let val = json!(42);
        let out = format_value(&val, &OutputFormat::Jsonl);
        assert_eq!(out, "42");
    }

    #[test]
    fn jsonl_paginated_flattens_array() {
        let val = json!({"events": [{"id": 1}, {"id": 2}]});
        let first = format_value_paginated(&val, &OutputFormat::Jsonl, true);
        let second = format_value_paginated(&val, &OutputFormat::Jsonl, false);
        let lines: Vec<&str> = first.lines().collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(first, second, "jsonl paginated ignores is_first_page");
    }

    #[test]
    fn resolve_default_format_env_jsonl() {
        assert_eq!(
            resolve_default_format(Some("jsonl"), false),
            OutputFormat::Jsonl
        );
    }

    #[test]
    fn pipeline_from_matches_explicit_jsonl_flag() {
        let matches = matches_for(&["test", "--format", "jsonl"]);
        let pipeline = OutputPipeline::from_matches(&matches, "test").unwrap();
        assert_eq!(pipeline.format, OutputFormat::Jsonl);
    }

    #[test]
    fn pipeline_emit_jsonl_flattens_array() {
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Jsonl,
            color_mode: ColorMode::Never,
            quiet: false,
            query: None,
        };
        let val = json!([{"a": 1}, {"a": 2}]);
        let mut buf: Vec<u8> = Vec::new();
        pipeline.emit(&mut buf, &val, false, true).unwrap();
        let s = String::from_utf8(buf).unwrap();
        let lines: Vec<&str> = s.trim_end().lines().collect();
        assert_eq!(
            lines.len(),
            2,
            "emit should flatten array to JSONL, got: {s}"
        );
    }

    // -----------------------------------------------------------------------
    // HTTP format
    // -----------------------------------------------------------------------

    #[test]
    fn parse_http_format() {
        assert_eq!(OutputFormat::parse("http"), Ok(OutputFormat::Http));
        assert_eq!(OutputFormat::parse("HTTP"), Ok(OutputFormat::Http));
        assert_eq!(OutputFormat::parse("Http"), Ok(OutputFormat::Http));
    }

    #[test]
    fn is_http_returns_true_for_http_format() {
        let pipeline = OutputPipeline {
            table_columns: None,
            table_page_widths: Default::default(),
            confirmation: None,
            projection: None,
            list_path: None,
            record: false,
            format: OutputFormat::Http,
            color_mode: ColorMode::Never,
            quiet: false,
            query: None,
        };
        assert!(pipeline.is_http());
    }

    #[test]
    fn is_http_returns_false_for_other_formats() {
        for fmt in [
            OutputFormat::Json,
            OutputFormat::Table,
            OutputFormat::Yaml,
            OutputFormat::Csv,
            OutputFormat::Raw,
            OutputFormat::Jsonl,
        ] {
            let pipeline = OutputPipeline {
                table_columns: None,
                table_page_widths: Default::default(),
                confirmation: None,
                projection: None,
                list_path: None,
                record: false,
                format: fmt,
                color_mode: ColorMode::Never,
                quiet: false,
                query: None,
            };
            assert!(!pipeline.is_http());
        }
    }

    #[test]
    fn resolve_default_format_env_http() {
        assert_eq!(
            resolve_default_format(Some("http"), false),
            OutputFormat::Http
        );
    }

    #[test]
    fn pipeline_from_matches_explicit_http_flag() {
        let matches = matches_for(&["test", "--format", "http"]);
        let pipeline = OutputPipeline::from_matches(&matches, "test").unwrap();
        assert_eq!(pipeline.format, OutputFormat::Http);
    }

    #[test]
    fn format_value_http_fallback_is_compact_json() {
        let val = json!({"name": "test", "n": 1});
        let out = format_value(&val, &OutputFormat::Http);
        assert!(!out.contains('\n'), "http fallback should be compact JSON");
        assert!(out.contains("\"name\":\"test\""));
    }

    #[test]
    fn format_value_paginated_http_fallback_is_compact_json() {
        let val = json!({"items": [1, 2]});
        let first = format_value_paginated(&val, &OutputFormat::Http, true);
        let second = format_value_paginated(&val, &OutputFormat::Http, false);
        assert!(!first.contains('\n'));
        assert_eq!(
            first, second,
            "http paginated fallback ignores is_first_page"
        );
    }
}

#[cfg(test)]
mod table_fit_tests {
    use super::*;
    use crate::table_layout::TableStyle;
    use serde_json::json;

    fn messages() -> Value {
        json!({ "messages": [
            {
                "body": "Bright Smile Dental hours:\nMon-Fri 9-5\nSat 10-2",
                "from": "+15005550006", "to": "+15558675310", "status": "delivered",
                "direction": "outbound-api", "accountId": "AC123", "errorCode": null,
                "url": "https://api.twilio.com/v1/Messages/SM1",
                "id": "SM1", "links": { "media": "https://api.twilio.com/v1/Messages/SM1/Media" }
            },
            {
                "body": "Your code is 1234", "from": "+15005550006", "to": "+15558675311",
                "status": "failed", "direction": "outbound-api", "accountId": "AC123",
                "errorCode": null, "url": "https://api.twilio.com/v1/Messages/SM2",
                "id": "SM2", "links": { "media": "https://api.twilio.com/v1/Messages/SM2/Media" }
            }
        ]})
    }

    fn lines(out: &str) -> Vec<&str> {
        out.lines().collect()
    }

    #[test]
    fn a_terminal_table_fits_its_width_and_keeps_the_useful_columns() {
        let style = TableStyle {
            width: Some(80),
            bold: false,
        };
        let out = format_table_styled(&messages(), true, style, None);
        for line in lines(&out) {
            assert!(line.chars().count() <= 80, "{line:?} in\n{out}");
        }
        let header = lines(&out)[0];
        for kept in ["id", "status", "body", "from", "to"] {
            assert!(
                header.split_whitespace().any(|h| h == kept),
                "{kept} in {header}"
            );
        }
        for hidden in ["url", "links.media", "errorCode", "accountId"] {
            assert!(!header.contains(hidden), "{hidden} in {header}");
        }
        assert!(header.starts_with("id  "), "{header}");
        assert_eq!(lines(&out).len(), 4, "{out}");
        assert!(out.contains("Bright Smile Dental h…"), "{out}");
    }

    #[test]
    fn piped_tables_keep_every_column_on_one_line_per_row() {
        let out = format_table_styled(&messages(), true, TableStyle::default(), None);
        assert!(lines(&out)[0].starts_with("accountId"), "{out}");
        assert!(lines(&out)[0].contains("links.media"), "{out}");
        assert!(out.contains("hours:↵Mon-Fri 9-5↵Sat"), "{out}");
        assert_eq!(lines(&out).len(), 4, "{out}");
        assert!(!out.contains('\x1b'), "{out}");
    }

    #[test]
    fn bold_headers_leave_the_rows_plain() {
        let style = TableStyle {
            width: Some(200),
            bold: true,
        };
        let out = format_table_styled(&messages(), true, style, None);
        assert!(lines(&out)[0].starts_with("\x1b[1m"), "{out}");
        assert!(
            lines(&out)[1..].iter().all(|l| !l.contains('\x1b')),
            "{out}"
        );
    }

    #[test]
    fn streamed_terminal_pages_reuse_the_first_page_columns() {
        let style = TableStyle {
            width: Some(80),
            bold: false,
        };
        let mut layout = None;
        let first = format_table_styled(&messages(), true, style, Some(&mut layout));
        let next = format_table_styled(&messages(), false, style, Some(&mut layout));
        let width = |out: &str| lines(out).last().unwrap().chars().count();
        assert_eq!(width(&first), width(&next));
        assert_eq!(lines(&next).len(), 2, "{next}");
    }

    #[test]
    fn a_terminal_record_keeps_each_field_on_one_line_within_the_width() {
        let style = TableStyle {
            width: Some(40),
            bold: true,
        };
        let record = json!({"id": "SM1", "body": "Hours:\nMon 9-5", "url": "https://api.twilio.com/v1/Messages/SM1"});
        let out = format_table_styled(&record, true, style, None);
        assert_eq!(lines(&out).len(), 3, "{out}");
        assert!(out.contains("\x1b[1mbody\x1b[0m  Hours:↵Mon 9-5"), "{out}");
        let plain = out.replace("\x1b[1m", "").replace("\x1b[0m", "");
        assert!(
            lines(&plain).iter().all(|l| l.chars().count() <= 40),
            "{plain}"
        );
    }

    #[test]
    fn a_streamed_page_missing_a_column_keeps_the_others_aligned() {
        let style = TableStyle {
            width: Some(80),
            bold: false,
        };
        let mut layout = None;
        let first = json!([{"name": "a", "status": "ok", "price": "1"}]);
        let next = json!([{"name": "b", "price": "2"}]);
        let first = format_table_styled(&first, true, style, Some(&mut layout));
        let next = format_table_styled(&next, false, style, Some(&mut layout));
        let header = lines(&first)[0];
        let row = lines(&next)[0];
        assert_eq!(row.find('2'), header.find("price"), "{first}{next}");
    }
}
