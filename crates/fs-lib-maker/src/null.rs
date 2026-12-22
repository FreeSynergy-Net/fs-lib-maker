//! Pattern: Null Object - the maker of last resort: a labelled box of the given size.

use fs_kernel_registry::Keyed;

use crate::{Being, GeneratorText, MakeError, MakeModel, Parameter, Recipe, Unit};

/// The null maker, key `null`: one kind (`box`) with a size. Used when no maker is found for a class, and by tests and the parameter
/// panel before a real maker is pinned.
#[derive(Clone, Copy, Debug, Default)]
pub struct NullMaker;

impl Keyed for NullMaker {
    fn key(&self) -> &'static str {
        "null"
    }
}

impl MakeModel for NullMaker {
    fn beings(&self) -> Vec<Being> {
        vec![Being::BOX]
    }

    fn parameters(&self, being: &Being) -> Result<Vec<Parameter>, MakeError> {
        if *being != Being::BOX {
            return Err(MakeError::UnknownBeing(being.clone()));
        }
        Ok(vec![
            Parameter::new("width", "size", Unit::Millimetre, 10, 20_000, 500),
            Parameter::new("depth", "size", Unit::Millimetre, 10, 20_000, 500),
            Parameter::new("height", "size", Unit::Millimetre, 10, 20_000, 500),
            Parameter::choice("colour", "look", &["grey", "red", "blue"], 0),
            Parameter::new("seed", "look", Unit::Seed, 0, i64::MAX, 0),
        ])
    }

    fn text(&self, recipe: &Recipe) -> Result<GeneratorText, MakeError> {
        self.check(recipe)?;
        let line = recipe
            .values()
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join(";");
        GeneratorText::of(line).ok_or_else(|| MakeError::UnknownBeing(recipe.being().clone()))
    }
}
