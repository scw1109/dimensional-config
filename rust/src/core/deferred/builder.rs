//! Experimental AST adapter into owned expressions and assignments.
use super::{DeferredConfig, Error, Expression, Segment, Substitution, Tree, Value};
use crate::hocon::parser::{AstField, AstNode};
use std::path::{Path, PathBuf};

pub(super) fn parse_text(input: &str, base: Option<&Path>) -> Result<DeferredConfig, Error> {
    Builder { stack: Vec::new() }.text(input, base, &[], &[])
}

pub(super) fn parse_file(path: &Path) -> Result<DeferredConfig, Error> {
    Builder { stack: Vec::new() }.file(path, &[], &[])
}

struct Builder {
    stack: Vec<PathBuf>,
}

impl Builder {
    fn file(
        &mut self,
        path: &Path,
        prefix: &[String],
        include_prefix: &[String],
    ) -> Result<DeferredConfig, Error> {
        let path = path
            .canonicalize()
            .map_err(|e| Error(format!("{}: {e}", path.display())))?;
        if self.stack.contains(&path) {
            return Err(Error(format!("include cycle: {}", path.display())));
        }
        let text = std::fs::read_to_string(&path).map_err(|e| Error(e.to_string()))?;
        if path
            .extension()
            .is_some_and(|extension| extension == "properties")
        {
            let parsed = crate::hocon::properties_to_hocon(&text).map_err(Error)?;
            let Value::Object(root) = super::super::convert_value(&parsed)? else {
                return Err(Error("properties root must be an object".into()));
            };
            return Ok(DeferredConfig {
                root: Tree {
                    fields: root
                        .iter()
                        .map(|(key, value)| (key.to_owned(), Expression::Value(value.clone())))
                        .collect(),
                    ..Tree::default()
                },
            });
        }
        self.stack.push(path.clone());
        let result = self.text(&text, path.parent(), prefix, include_prefix);
        self.stack.pop();
        result
    }

    fn text(
        &mut self,
        input: &str,
        base: Option<&Path>,
        prefix: &[String],
        include_prefix: &[String],
    ) -> Result<DeferredConfig, Error> {
        let tokens = crate::hocon::tokenize(input).map_err(|e| Error(e.to_string()))?;
        let ast = crate::hocon::parser::parse_tokens(&tokens).map_err(|e| Error(e.to_string()))?;
        match ast {
            AstNode::Object { fields, .. } => self.object(fields, base, prefix, include_prefix),
            _ => Err(Error("configuration root must be an object".into())),
        }
    }

    fn object(
        &mut self,
        fields: Vec<AstField>,
        base: Option<&Path>,
        prefix: &[String],
        include_prefix: &[String],
    ) -> Result<DeferredConfig, Error> {
        let mut config = DeferredConfig {
            root: Tree::default(),
        };
        for field in fields {
            if let AstNode::Include {
                path,
                required,
                is_file,
                ..
            } = &field.value
            {
                let base = if *is_file {
                    std::env::current_dir().map_err(|e| Error(e.to_string()))?
                } else {
                    base.map(Path::to_path_buf)
                        .unwrap_or(std::env::current_dir().map_err(|e| Error(e.to_string()))?)
                };
                let path = base.join(path);
                let candidates = if path.extension().is_some() {
                    vec![path]
                } else {
                    ["properties", "json", "conf"]
                        .iter()
                        .map(|ext| path.with_extension(ext))
                        .collect()
                };
                let mut found = false;
                for candidate in candidates {
                    if candidate.exists() {
                        found = true;
                        let included = self.file(&candidate, prefix, prefix)?;
                        config.root.merge_include(included.root, prefix)?;
                    }
                }
                if *required && !found {
                    return Err(Error("required include file not found".into()));
                }
                continue;
            }
            if field.key.is_empty() {
                return Err(Error("unsupported include directive".into()));
            }
            let mut full = prefix.to_vec();
            full.extend(field.key.iter().cloned());
            let value = self.value(field.value, base, &full, include_prefix)?;
            let value = if field.append {
                Expression::Concat {
                    nodes: vec![
                        Expression::Substitution(Substitution {
                            segments: full
                                .iter()
                                .map(|key| Segment {
                                    text: key.clone(),
                                    line: field.pos.line,
                                    column: field.pos.col,
                                })
                                .collect(),
                            optional: true,
                            known_absent: false,
                            list_suffix: false,
                            line: field.pos.line,
                            column: field.pos.col,
                            prefix_len: 0,
                        }),
                        Expression::Array(vec![value]),
                    ],
                    separators: vec![false, false],
                    line: field.pos.line,
                    column: field.pos.col,
                }
            } else {
                value
            };
            config.root.assign_at(&field.key, prefix, value)?;
        }
        Ok(config)
    }

    fn value(
        &mut self,
        node: AstNode,
        base: Option<&Path>,
        prefix: &[String],
        include_prefix: &[String],
    ) -> Result<Expression, Error> {
        Ok(match node {
            AstNode::Scalar { value, .. } => Expression::Value(super::super::convert_value(
                &crate::hocon::HoconValue::Scalar(value),
            )?),
            AstNode::Object { fields, .. } => {
                Expression::Object(self.object(fields, base, prefix, include_prefix)?.root)
            }
            AstNode::Array { items, .. } => {
                let values: Vec<_> = items
                    .into_iter()
                    .map(|item| self.value(item, base, prefix, include_prefix))
                    .collect::<Result<_, _>>()?;
                if values
                    .iter()
                    .all(|item| matches!(item, Expression::Value(_)))
                {
                    Expression::Value(Value::Array(
                        values
                            .into_iter()
                            .map(|item| match item {
                                Expression::Value(value) => value,
                                _ => unreachable!(),
                            })
                            .collect(),
                    ))
                } else {
                    Expression::Array(values)
                }
            }
            AstNode::Concat { nodes, pos } => {
                let separators = nodes
                    .iter()
                    .map(|node| {
                        matches!(
                            node,
                            AstNode::Scalar {
                                separator: true,
                                ..
                            }
                        )
                    })
                    .collect();
                Expression::Concat {
                    nodes: nodes
                        .into_iter()
                        .map(|node| self.value(node, base, prefix, include_prefix))
                        .collect::<Result<_, _>>()?,
                    separators,
                    line: pos.line,
                    column: pos.col,
                }
            }
            AstNode::Substitution {
                segments,
                optional,
                list_suffix,
                pos,
                ..
            } => {
                let mut parts: Vec<Segment> = include_prefix
                    .iter()
                    .map(|text| Segment {
                        text: text.clone(),
                        line: pos.line,
                        column: pos.col,
                    })
                    .collect();
                parts.extend(segments.into_iter().map(|s| Segment {
                    text: s.text,
                    line: s.line,
                    column: s.col,
                }));
                Expression::Substitution(Substitution {
                    segments: parts,
                    optional,
                    known_absent: false,
                    list_suffix,
                    line: pos.line,
                    column: pos.col,
                    prefix_len: include_prefix.len(),
                })
            }
            AstNode::Include { .. } => {
                return Err(Error("include cannot be used as a value".into()))
            }
            #[cfg(feature = "include-package")]
            AstNode::PackageInclude { .. } => {
                return Err(Error(
                    "package includes are not supported by the owned builder".into(),
                ))
            }
        })
    }
}
