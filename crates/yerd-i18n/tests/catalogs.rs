//! Completeness checks for the embedded Fluent catalogs: every file parses
//! cleanly, no id is defined twice in a language, the translations define
//! exactly the en ids (per-command `help-*` ids excepted),
//! and every id uses the same `$variables` in every language.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::collections::{BTreeMap, BTreeSet};

use fluent_syntax::ast::{
    CallArguments, Entry, Expression, InlineExpression, Pattern, PatternElement,
};
use yerd_i18n::{catalog_sources, Language, CATALOG_FILES};

type Vars = BTreeSet<String>;

fn collect_inline(expr: &InlineExpression<&str>, out: &mut Vars) {
    match expr {
        InlineExpression::VariableReference { id } => {
            out.insert(id.name.to_owned());
        }
        InlineExpression::FunctionReference { arguments, .. }
        | InlineExpression::TermReference {
            arguments: Some(arguments),
            ..
        } => collect_call(arguments, out),
        InlineExpression::Placeable { expression } => collect_expression(expression, out),
        _ => {}
    }
}

fn collect_call(args: &CallArguments<&str>, out: &mut Vars) {
    for positional in &args.positional {
        collect_inline(positional, out);
    }
    for named in &args.named {
        collect_inline(&named.value, out);
    }
}

fn collect_expression(expr: &Expression<&str>, out: &mut Vars) {
    match expr {
        Expression::Inline(inline) => collect_inline(inline, out),
        Expression::Select { selector, variants } => {
            collect_inline(selector, out);
            for variant in variants {
                collect_pattern(&variant.value, out);
            }
        }
    }
}

fn collect_pattern(pattern: &Pattern<&str>, out: &mut Vars) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            collect_expression(expression, out);
        }
    }
}

/// Every message id in `lang` mapped to its variables, asserting a clean parse
/// and no duplicate ids along the way.
fn messages(lang: Language) -> BTreeMap<String, Vars> {
    let mut out = BTreeMap::new();
    for (file, source) in CATALOG_FILES.iter().zip(catalog_sources(lang)) {
        let resource = fluent_syntax::parser::parse(source).unwrap_or_else(|(_, errors)| {
            panic!("{}/{file}.ftl has parse errors: {errors:?}", lang.as_str())
        });
        for entry in &resource.body {
            match entry {
                Entry::Message(message) => {
                    let mut vars = Vars::new();
                    if let Some(value) = &message.value {
                        collect_pattern(value, &mut vars);
                    }
                    for attribute in &message.attributes {
                        collect_pattern(&attribute.value, &mut vars);
                    }
                    let previous = out.insert(message.id.name.to_owned(), vars);
                    assert!(
                        previous.is_none(),
                        "{}: duplicate id {}",
                        lang.as_str(),
                        message.id.name
                    );
                }
                Entry::Junk { content } => {
                    panic!("{}/{file}.ftl has junk: {content:?}", lang.as_str())
                }
                _ => {}
            }
        }
    }
    out
}

/// Per-command help ids are checked against the clap tree by the CLI, not here.
/// The `help-heading-*` ids are not exempt.
fn exempt(id: &str) -> bool {
    id.starts_with("help-") && !id.starts_with("help-heading-")
}

fn checked(lang: Language) -> BTreeMap<String, Vars> {
    messages(lang)
        .into_iter()
        .filter(|(id, _)| !exempt(id))
        .collect()
}

#[test]
fn every_catalog_parses_without_errors_or_duplicates() {
    for lang in Language::ALL {
        let _ = messages(lang);
    }
}

#[test]
fn translations_define_exactly_the_english_ids() {
    let en: BTreeSet<String> = checked(Language::En).into_keys().collect();
    for lang in Language::ALL
        .into_iter()
        .filter(|&lang| lang != Language::En)
    {
        let other: BTreeSet<String> = checked(lang).into_keys().collect();
        let missing: Vec<_> = en.difference(&other).collect();
        let stale: Vec<_> = other.difference(&en).collect();
        assert!(
            missing.is_empty() && stale.is_empty(),
            "{}: missing {missing:?}, not in en {stale:?}",
            lang.as_str()
        );
    }
}

#[test]
fn every_id_uses_the_same_variables_in_every_language() {
    let en = checked(Language::En);
    for lang in Language::ALL
        .into_iter()
        .filter(|&lang| lang != Language::En)
    {
        for (id, vars) in checked(lang) {
            if let Some(expected) = en.get(&id) {
                assert_eq!(&vars, expected, "{}: {id}", lang.as_str());
            }
        }
    }
}

#[test]
fn english_has_no_per_command_help_ids() {
    let per_command: Vec<String> = messages(Language::En)
        .into_keys()
        .filter(|id| exempt(id))
        .collect();
    assert!(per_command.is_empty(), "{per_command:?}");
}

#[test]
fn every_id_resolves_in_its_own_language() {
    for lang in Language::ALL {
        for id in messages(lang).into_keys() {
            assert!(yerd_i18n::has_message(lang, &id), "{}: {id}", lang.as_str());
        }
    }
}
