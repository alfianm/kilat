//! Engine highlight berbasis query tree-sitter, dengan injection.
//!
//! Aturan prioritas sama dengan highlighter `CodeEditor` gpui-component:
//! untuk node dengan range identik, capture dari match yang muncul lebih dulu
//! menang; capture yang muncul belakangan menimpa sub-range capture sebelumnya;
//! span dari bahasa injeksi menimpa span bahasa induk. Dipakai untuk golden
//! test, bracket colorizer, dan benchmark.

use std::{
    collections::HashMap,
    ops::Range,
    sync::{Arc, Mutex, OnceLock},
};

use streaming_iterator::StreamingIterator as _;
use tree_sitter::{Node, Parser, Query, QueryCursor, Tree};

use crate::{LanguageId, Scope, SyntaxError, language::by_name, scope_for_capture};

/// Batas kedalaman injection bersarang (PHP → HTML → JS sudah 2).
const MAX_INJECTION_DEPTH: usize = 3;

/// Satu rentang byte berwarna.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub range: Range<usize>,
    /// Nama capture tanpa `@`.
    pub capture: Arc<str>,
    pub scope: Option<Scope>,
    /// Bahasa yang menghasilkan capture (berbeda dari bahasa file untuk
    /// injection).
    pub language: LanguageId,
}

pub(crate) struct Config {
    pub(crate) grammar: tree_sitter::Language,
    highlights: Query,
    capture_names: Vec<Arc<str>>,
    injections: Option<Query>,
    pub(crate) brackets: Option<Query>,
}

/// Satu tree hasil parse: dokumen utama atau satu lapisan injection.
#[derive(Clone)]
pub(crate) struct Layer {
    pub(crate) language: LanguageId,
    pub(crate) config: Arc<Config>,
    pub(crate) tree: Tree,
}

/// Query tanpa pola (hanya komentar/kosong) dianggap tidak ada.
fn has_patterns(source: &str) -> bool {
    source
        .lines()
        .any(|line| !line.trim().is_empty() && !line.trim_start().starts_with(';'))
}

fn configs() -> &'static Mutex<HashMap<LanguageId, Arc<Config>>> {
    static CONFIGS: OnceLock<Mutex<HashMap<LanguageId, Arc<Config>>>> = OnceLock::new();
    CONFIGS.get_or_init(Default::default)
}

/// Konfigurasi (grammar + query terkompilasi) per bahasa, di-cache.
pub(crate) fn config(id: LanguageId) -> Result<Arc<Config>, SyntaxError> {
    if let Ok(cache) = configs().lock()
        && let Some(config) = cache.get(&id)
    {
        return Ok(config.clone());
    }

    let language = id.language();
    let grammar = language.grammar().ok_or(SyntaxError::NoGrammar(id))?;
    let compile = |source: &str| {
        Query::new(&grammar, source).map_err(|err| SyntaxError::Query {
            language: id,
            message: err.to_string(),
        })
    };
    let highlights = compile(language.highlights)?;
    let injections = if has_patterns(language.injections) {
        Some(compile(language.injections)?)
    } else {
        None
    };
    let brackets = if has_patterns(language.brackets) {
        Some(compile(language.brackets)?)
    } else {
        None
    };
    let capture_names = highlights
        .capture_names()
        .iter()
        .map(|name| Arc::<str>::from(*name))
        .collect();
    let config = Arc::new(Config {
        grammar,
        highlights,
        capture_names,
        injections,
        brackets,
    });

    if let Ok(mut cache) = configs().lock() {
        cache.insert(id, config.clone());
    }
    Ok(config)
}

/// Kompilasi query bahasa `id` lebih awal (mis. di thread pembaca file)
/// supaya parse pertama tidak menanggung biaya kompilasi.
pub fn prepare(id: LanguageId) -> Result<(), SyntaxError> {
    if id.language().has_grammar() {
        config(id)?;
    }
    Ok(())
}

/// Parse penuh `source` dengan grammar bahasa `id`.
pub fn parse(id: LanguageId, source: &str) -> Result<Tree, SyntaxError> {
    let config = config(id)?;
    parse_with(&config.grammar, source, &[], None)
}

fn parse_with(
    grammar: &tree_sitter::Language,
    source: &str,
    ranges: &[tree_sitter::Range],
    old_tree: Option<&Tree>,
) -> Result<Tree, SyntaxError> {
    let mut parser = Parser::new();
    parser
        .set_language(grammar)
        .map_err(|err| SyntaxError::Parse(err.to_string()))?;
    if !ranges.is_empty() {
        parser
            .set_included_ranges(ranges)
            .map_err(|err| SyntaxError::Parse(err.to_string()))?;
    }
    parser
        .parse(source, old_tree)
        .ok_or_else(|| SyntaxError::Parse("parser berhenti tanpa tree".into()))
}

/// Parse `source` beserta semua lapisan injection (pre-order: induk sebelum
/// anak-anaknya).
pub(crate) fn parse_layers(id: LanguageId, source: &str) -> Result<Vec<Layer>, SyntaxError> {
    parse_layers_with(id, source, None)
}

/// Seperti [`parse_layers`], dengan tree lama (sudah di-`edit`) untuk parse
/// inkremental dokumen utama.
pub(crate) fn parse_layers_with(
    id: LanguageId,
    source: &str,
    old_tree: Option<&Tree>,
) -> Result<Vec<Layer>, SyntaxError> {
    let config = config(id)?;
    let tree = parse_with(&config.grammar, source, &[], old_tree)?;
    let mut layers = Vec::new();
    push_layers(id, config, tree, source, 0, &mut layers);
    Ok(layers)
}

fn push_layers(
    language: LanguageId,
    config: Arc<Config>,
    tree: Tree,
    source: &str,
    depth: usize,
    out: &mut Vec<Layer>,
) {
    let children = if depth < MAX_INJECTION_DEPTH {
        injection_layers(&config, &tree, source)
    } else {
        Vec::new()
    };
    out.push(Layer {
        language,
        config,
        tree,
    });
    for (child_language, ranges) in children {
        let Ok(child) = config_for_injection(child_language) else {
            continue;
        };
        let Ok(child_tree) = parse_with(&child.grammar, source, &ranges, None) else {
            continue;
        };
        push_layers(child_language, child, child_tree, source, depth + 1, out);
    }
}

/// Highlight seluruh `source`. Hasil: span tidak tumpang tindih, terurut.
pub fn highlight(id: LanguageId, source: &str) -> Result<Vec<Span>, SyntaxError> {
    if !id.language().has_grammar() {
        return Ok(Vec::new());
    }
    let mut captures = Vec::new();
    for layer in parse_layers(id, source)? {
        collect_layer(
            layer.language,
            &layer.config,
            &layer.tree,
            source,
            &mut captures,
        );
    }
    Ok(flatten(source.len(), captures))
}

/// Capture mentah satu lapisan dalam urutan prioritas (belakangan menimpa).
fn collect_layer(id: LanguageId, config: &Config, tree: &Tree, source: &str, out: &mut Vec<Span>) {
    collect_layer_in(id, config, tree, source, None, out);
}

fn collect_layer_in(
    id: LanguageId,
    config: &Config,
    tree: &Tree,
    source: &str,
    range: Option<Range<usize>>,
    out: &mut Vec<Span>,
) {
    let mut cursor = QueryCursor::new();
    if let Some(range) = range {
        cursor.set_byte_range(range);
    }
    let mut matches = cursor.matches(&config.highlights, tree.root_node(), source.as_bytes());
    let mut last: Option<Span> = None;
    while let Some(m) = matches.next() {
        for capture in m.captures {
            let range = capture.node.byte_range();
            if range.is_empty() {
                continue;
            }
            let name = config.capture_names[capture.index as usize].clone();
            // Range identik dengan capture sebelumnya: capture pertama menang.
            if last.as_ref().is_some_and(|prev| prev.range == range) {
                continue;
            }
            let span = Span {
                range,
                scope: scope_for_capture(&name),
                capture: name,
                language: id,
            };
            last = Some(span.clone());
            out.push(span);
        }
    }
}

fn config_for_injection(id: LanguageId) -> Result<Arc<Config>, SyntaxError> {
    config(id)
}

/// Kumpulkan layer injection: bahasa + range yang di-parse bersama.
/// Pattern dengan `#set! injection.combined` digabung jadi satu layer.
fn injection_layers(
    config: &Config,
    tree: &Tree,
    source: &str,
) -> Vec<(LanguageId, Vec<tree_sitter::Range>)> {
    let Some(query) = &config.injections else {
        return Vec::new();
    };
    let content_index = query.capture_index_for_name("injection.content");
    let language_index = query.capture_index_for_name("injection.language");

    let mut layers: Vec<(LanguageId, Vec<tree_sitter::Range>)> = Vec::new();
    let mut combined: HashMap<(usize, LanguageId), usize> = HashMap::new();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(query, tree.root_node(), source.as_bytes());
    while let Some(m) = matches.next() {
        let mut language_name: Option<String> = None;
        let mut is_combined = false;
        for property in query.property_settings(m.pattern_index) {
            match property.key.as_ref() {
                "injection.language" => {
                    language_name = property.value.as_deref().map(str::to_string);
                }
                "injection.combined" => is_combined = true,
                _ => {}
            }
        }
        let mut contents: Vec<Node> = Vec::new();
        for capture in m.captures {
            if Some(capture.index) == content_index {
                contents.push(capture.node);
            } else if Some(capture.index) == language_index && language_name.is_none() {
                language_name = source
                    .get(capture.node.byte_range())
                    .map(|text| text.trim().to_string());
            }
        }
        let Some(language) = language_name
            .as_deref()
            .and_then(by_name)
            .filter(|language| language.has_grammar())
        else {
            continue;
        };
        let ranges: Vec<tree_sitter::Range> = contents
            .iter()
            .map(|node| node.range())
            .filter(|range| range.start_byte < range.end_byte)
            .collect();
        if ranges.is_empty() {
            continue;
        }
        if is_combined {
            let key = (m.pattern_index, language.id);
            if let Some(&index) = combined.get(&key) {
                layers[index].1.extend(ranges);
            } else {
                combined.insert(key, layers.len());
                layers.push((language.id, ranges));
            }
        } else {
            layers.push((language.id, ranges));
        }
    }

    for (_, ranges) in &mut layers {
        ranges.sort_by_key(|range| range.start_byte);
        ranges.dedup_by(|b, a| b.start_byte < a.end_byte);
    }
    layers
}

/// Ubah capture bertumpuk menjadi span datar: capture belakangan menimpa
/// byte yang ia tutupi.
fn flatten(len: usize, captures: Vec<Span>) -> Vec<Span> {
    flatten_range(0..len, captures)
}

/// [`flatten`] terbatas pada `window` (koordinat dokumen).
fn flatten_range(window: Range<usize>, captures: Vec<Span>) -> Vec<Span> {
    const NONE: u32 = u32::MAX;
    let base = window.start;
    let len = window.end.saturating_sub(base);
    let mut owner = vec![NONE; len];
    for (index, span) in captures.iter().enumerate() {
        let start = span.range.start.max(base) - base;
        let end = span.range.end.min(window.end).saturating_sub(base);
        if start < end {
            owner[start..end].fill(index as u32);
        }
    }

    let mut spans = Vec::new();
    let mut start = 0;
    while start < len {
        let current = owner[start];
        let mut end = start + 1;
        while end < len && owner[end] == current {
            end += 1;
        }
        if current != NONE {
            let source = &captures[current as usize];
            spans.push(Span {
                range: base + start..base + end,
                capture: source.capture.clone(),
                scope: source.scope,
                language: source.language,
            });
        }
        start = end;
    }
    spans
}

/// Hasil parse satu dokumen (tree utama + lapisan injection) yang bisa
/// disimpan, di-`edit` mengikuti ketikan, dan dipakai untuk highlight
/// rentang yang terlihat saja. Dipakai highlighter editor.
#[derive(Clone)]
pub struct SyntaxSnapshot {
    language: LanguageId,
    layers: Vec<Layer>,
}

impl SyntaxSnapshot {
    /// Parse `source`. Kalau `previous` diberikan (dan sudah di-`edit` sesuai
    /// perubahan), tree utamanya dipakai untuk parse inkremental.
    pub fn parse(
        id: LanguageId,
        source: &str,
        previous: Option<&SyntaxSnapshot>,
    ) -> Result<Self, SyntaxError> {
        let old_tree = previous
            .filter(|previous| previous.language == id)
            .and_then(|previous| previous.layers.first())
            .map(|layer| &layer.tree);
        Ok(Self {
            language: id,
            layers: parse_layers_with(id, source, old_tree)?,
        })
    }

    pub fn language(&self) -> LanguageId {
        self.language
    }

    /// Geser semua tree mengikuti satu edit teks (sebelum parse ulang).
    pub fn edit(&mut self, edit: &tree_sitter::InputEdit) {
        for layer in &mut self.layers {
            layer.tree.edit(edit);
        }
    }

    /// Span datar untuk `range` saja (urutan prioritas sama dengan
    /// [`highlight`]). `source` = teks dokumen saat ini.
    pub fn highlight_range(&self, source: &str, range: Range<usize>) -> Vec<Span> {
        let range = range.start.min(source.len())..range.end.min(source.len());
        if range.is_empty() {
            return Vec::new();
        }
        let mut captures = Vec::new();
        for layer in &self.layers {
            collect_layer_in(
                layer.language,
                &layer.config,
                &layer.tree,
                source,
                Some(range.clone()),
                &mut captures,
            );
        }
        flatten_range(range, captures)
    }
}
