#![cfg_attr(not(any(unix, windows, target_os = "redox")), allow(unused_imports))]

use std::env;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use debugid::DebugId;
use hashbrown::HashMap;
use rustc_hash::{FxBuildHasher, FxHashMap};
use url::Url;

use crate::errors::Result;
use crate::types::{RawSource, RawToken, SourceMap, Token};
use crate::SourceView;

/// Helper for sourcemap generation
///
/// This helper exists because generating and modifying `SourceMap`
/// objects is generally not very comfortable.  As a general aid this
/// type can help.
pub struct SourceMapBuilder {
    file: Option<Arc<str>>,
    name_map: FxHashMap<Arc<str>, u32>,
    names: Vec<Arc<str>>,
    tokens: Vec<RawToken>,
    source_map: HashMap<SourceKey, u32, FxBuildHasher>,
    source_root: Option<Arc<str>>,
    sources: Vec<Source>,
    sources_mapping: Vec<u32>,
    debug_id: Option<DebugId>,
}

#[cfg(any(unix, windows, target_os = "redox"))]
fn resolve_local_reference(base: &Url, reference: &str) -> Option<PathBuf> {
    let url = match base.join(reference) {
        Ok(url) => {
            if url.scheme() != "file" {
                return None;
            }
            url
        }
        Err(_) => {
            return None;
        }
    };

    url.to_file_path().ok()
}

impl SourceMapBuilder {
    /// Creates a new source map builder and sets the file.
    pub fn new(file: Option<&str>) -> SourceMapBuilder {
        SourceMapBuilder {
            file: file.map(Into::into),
            name_map: FxHashMap::default(),
            names: vec![],
            tokens: vec![],
            source_map: HashMap::default(),
            source_root: None,
            sources: vec![],
            sources_mapping: vec![],
            debug_id: None,
        }
    }

    /// Sets the debug id for the sourcemap (optional)
    pub fn set_debug_id(&mut self, debug_id: Option<DebugId>) {
        self.debug_id = debug_id;
    }

    /// Sets the file for the sourcemap (optional)
    pub fn set_file<T: Into<Arc<str>>>(&mut self, value: Option<T>) {
        self.file = value.map(Into::into);
    }

    /// Returns the currently set file.
    pub fn get_file(&self) -> Option<&str> {
        self.file.as_deref()
    }

    /// Sets a new value for the source_root.
    pub fn set_source_root<T: Into<Arc<str>>>(&mut self, value: Option<T>) {
        self.source_root = value.map(Into::into);
    }

    /// Returns the embedded source_root in case there is one.
    pub fn get_source_root(&self) -> Option<&str> {
        self.source_root.as_deref()
    }

    /// Registers a new source with the builder and returns the source ID.
    pub fn add_source(&mut self, name: Option<&str>, contents: Option<&str>) -> u32 {
        self.add_source_with_id(name, contents, !0)
    }

    fn add_source_with_id(
        &mut self,
        name: Option<&str>,
        contents: Option<&str>,
        old_id: u32,
    ) -> u32 {
        if name.is_none() && contents.is_none() {
            return u32::MAX;
        }

        if let Some(id) = self.source_map.get(&(name, contents)) {
            return *id;
        }

        let name = name.map(Arc::from);
        let contents = contents.map(Arc::from);

        let count = self.sources.len() as u32;

        self.sources.push(Source {
            name: name.clone(),
            contents: contents.clone(),
            ignored: false,
        });
        self.sources_mapping.push(old_id);
        self.source_map.insert(SourceKey(name, contents), count);

        count
    }

    /// Changes the source name for an already set source.
    pub fn set_source_name(&mut self, src_id: u32, name: Option<&str>) {
        assert!(
            src_id != !0,
            "Cannot set source name for tombstone source id"
        );
        self.sources[src_id as usize].name = name.map(Arc::from);
    }

    /// Changes the source name for an already set source.
    pub fn set_source_contents(&mut self, src_id: u32, contents: Option<&str>) {
        assert!(
            src_id != !0,
            "Cannot set source contents for tombstone source id"
        );
        self.sources[src_id as usize].contents = contents.map(Arc::from);
    }

    /// Looks up a source name for an ID.
    pub fn get_source_name(&self, src_id: u32) -> Option<&str> {
        self.sources
            .get(src_id as usize)
            .and_then(|x| x.name.as_deref())
    }

    /// Returns the current source contents for a source.
    pub fn get_source_contents(&self, src_id: u32) -> Option<&str> {
        self.sources
            .get(src_id as usize)
            .and_then(|x| x.contents.as_deref())
    }

    pub fn add_to_ignore_list(&mut self, src_id: u32) {
        self.sources[src_id as usize].ignored = true;
    }

    /// Checks if a given source ID has source contents available.
    pub fn has_source_contents(&self, src_id: u32) -> bool {
        self.get_source_contents(src_id).is_some()
    }

    /// Loads source contents from locally accessible files if referenced
    /// accordingly.  Returns the number of loaded source contents
    #[cfg(any(unix, windows, target_os = "redox"))]
    pub fn load_local_source_contents(&mut self, base_path: Option<&Path>) -> Result<usize> {
        let mut abs_path = env::current_dir()?;
        if let Some(path) = base_path {
            abs_path.push(path);
        }
        let base_url = Url::from_directory_path(&abs_path).unwrap();

        let mut to_read = vec![];
        for (SourceKey(name, _), &src_id) in self.source_map.iter() {
            if self.has_source_contents(src_id) {
                continue;
            }
            if let Some(name) = name {
                if let Some(path) = resolve_local_reference(&base_url, name) {
                    to_read.push((src_id, path));
                }
            }
        }

        let rv = to_read.len();
        for (src_id, path) in to_read {
            if let Ok(mut f) = fs::File::open(path) {
                let mut contents = String::new();
                if f.read_to_string(&mut contents).is_ok() {
                    self.sources[src_id as usize].contents = Some(Arc::from(contents));
                }
            }
        }

        Ok(rv)
    }

    /// Registers a name with the builder and returns the name ID.
    pub fn add_name(&mut self, name: &str) -> u32 {
        let count = self.names.len() as u32;
        let id = *self.name_map.entry(name.into()).or_insert(count);
        if id == count {
            self.names.push(name.into());
        }
        id
    }

    /// Adds a new mapping to the builder.
    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &mut self,
        dst_line: u32,
        dst_col: u32,
        src_line: u32,
        src_col: u32,
        source_name: Option<&str>,
        source_contents: Option<&str>,
        name: Option<&str>,
        is_range: bool,
    ) -> RawToken {
        self.add_with_id(
            dst_line,
            dst_col,
            src_line,
            src_col,
            source_name,
            source_contents,
            !0,
            name,
            is_range,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn add_with_id(
        &mut self,
        dst_line: u32,
        dst_col: u32,
        src_line: u32,
        src_col: u32,
        source_name: Option<&str>,
        source_contents: Option<&str>,
        source_id: u32,
        name: Option<&str>,
        is_range: bool,
    ) -> RawToken {
        let src_id = match (source_name, source_contents) {
            (None, None) => !0,
            _ => self.add_source_with_id(source_name, source_contents, source_id),
        };
        let name_id = match name {
            Some(name) => self.add_name(name),
            None => !0,
        };
        let raw = RawToken {
            dst_line,
            dst_col,
            src_line,
            src_col,
            src_id,
            name_id,
            is_range,
        };
        self.tokens.push(raw);
        raw
    }

    /// Adds a new mapping to the builder.
    #[allow(clippy::too_many_arguments)]
    pub fn add_raw(
        &mut self,
        dst_line: u32,
        dst_col: u32,
        src_line: u32,
        src_col: u32,
        source: Option<u32>,
        name: Option<u32>,
        is_range: bool,
    ) -> RawToken {
        let src_id = source.unwrap_or(!0);
        let name_id = name.unwrap_or(!0);
        let raw = RawToken {
            dst_line,
            dst_col,
            src_line,
            src_col,
            src_id,
            name_id,
            is_range,
        };
        self.tokens.push(raw);
        raw
    }

    /// Shortcut for adding a new mapping based of an already existing token,
    /// optionally removing the name.
    pub fn add_token(
        &mut self,
        token: &Token<'_>,
        with_name: bool,
        with_source_contents: bool,
    ) -> RawToken {
        let name = if with_name { token.get_name() } else { None };
        let source = token.get_source();
        let source_name = source.and_then(|source| source.name());
        let source_contents = token
            .get_source()
            .and_then(|source| source.contents())
            .filter(|_| with_source_contents);

        self.add_with_id(
            token.get_dst_line(),
            token.get_dst_col(),
            token.get_src_line(),
            token.get_src_col(),
            source_name,
            source_contents,
            token.get_src_id(),
            name,
            token.is_range(),
        )
    }

    /// Strips common prefixes from the sources in the builder
    pub fn strip_prefixes<S: AsRef<str>>(&mut self, prefixes: &[S]) {
        for source in self.sources.iter_mut() {
            for prefix in prefixes {
                let mut prefix = prefix.as_ref().to_string();
                if !prefix.ends_with('/') {
                    prefix.push('/');
                }
                if let Some(name) = source.name.as_mut() {
                    if name.starts_with(&prefix) {
                        *name = name[prefix.len()..].into();
                        break;
                    }
                }
            }
        }
    }

    pub(crate) fn take_mapping(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.sources_mapping)
    }

    /// Converts the builder into a sourcemap.
    pub fn into_sourcemap(self) -> SourceMap {
        let sources = self
            .sources
            .into_iter()
            .map(|source| RawSource {
                original_name: source.name.clone(),
                name: source.name,
                contents: source.contents.map(SourceView::new),
                scopes: None,
                ignored: source.ignored,
            })
            .collect();

        let mut sm = SourceMap::new(self.file, self.tokens, self.names, sources);
        sm.set_source_root(self.source_root);
        sm.set_debug_id(self.debug_id);

        sm
    }
}

#[derive(Debug, Clone)]
struct Source {
    name: Option<Arc<str>>,
    contents: Option<Arc<str>>,
    ignored: bool,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct SourceKey(Option<Arc<str>>, Option<Arc<str>>);

impl<'a> hashbrown::Equivalent<SourceKey> for (Option<&'a str>, Option<&'a str>) {
    fn equivalent(&self, key: &SourceKey) -> bool {
        self.0 == key.0.as_deref() && self.1 == key.1.as_deref()
    }
}
