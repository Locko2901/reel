//! What a clip from the library on a PC brings to a server besides its file and the fields an
//! upload always had (title, game, recorded time, kind): its words, its marks and its edits.
use crate::recipe::CutRecipe;
use serde::{Deserialize, Serialize};

/// The most edits one clip brings along.
pub const CUTS_MAX: usize = 50;
/// The most collections one clip brings along.
pub const COLLECTIONS_MAX: usize = 50;
pub const DESCRIPTION_MAX: usize = 5000;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Carry {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Where the recorded time came from, as the library on the PC kept it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recorded_source: Option<String>,
    /// The poster's frame, in seconds into the current version; none for the automatic one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poster_time: Option<f64>,
    pub others_footage: bool,
    pub starred: bool,
    /// The names of the collections made by hand that hold the clip; a game's follows its game.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub collections: Vec<String>,
    /// The edits, oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<CarriedCut>,
    /// The key of the edit that is the current version; none when the original is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<String>,
}

/// One edit: its recipe, and a key that stays with it on the server (its id in the library it
/// came from), so the same edit sent again is known.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CarriedCut {
    pub key: String,
    pub recipe: CutRecipe,
}

/// The sources of a recorded time a server shows words for; the app's own is the device's.
pub fn recorded_source(s: &str) -> Option<&'static str> {
    Some(match s {
        "name" => "name",
        "container" => "container",
        "file time" => "file time",
        "imported" => "imported",
        "desktop" | "device" => "device",
        _ => return None,
    })
}

impl Carry {
    /// What a server keeps of it: the words trimmed, known sources, each recipe checked; an
    /// error names what cannot be kept.
    pub fn checked(mut self) -> Result<Carry, String> {
        self.description = self
            .description
            .trim()
            .chars()
            .take(DESCRIPTION_MAX)
            .collect();
        self.recorded_source = self
            .recorded_source
            .as_deref()
            .and_then(recorded_source)
            .map(str::to_string);
        self.poster_time = self.poster_time.filter(|t| t.is_finite() && *t >= 0.0);
        let mut names: Vec<String> = Vec::new();
        for n in self.collections {
            let n = n.trim().to_string();
            if n.is_empty() || n.chars().count() > 80 {
                return Err("a collection's name is 1 to 80 characters".into());
            }
            if !names.iter().any(|m| m.to_lowercase() == n.to_lowercase()) {
                names.push(n);
            }
        }
        if names.len() > COLLECTIONS_MAX {
            return Err(format!(
                "a clip brings at most {COLLECTIONS_MAX} collections"
            ));
        }
        self.collections = names;
        if self.cuts.len() > CUTS_MAX {
            return Err(format!("a clip brings at most {CUTS_MAX} edits"));
        }
        let mut cuts = Vec::with_capacity(self.cuts.len());
        for c in self.cuts {
            let key = c.key.trim().to_string();
            if key.is_empty() || key.len() > 64 || cuts.iter().any(|d: &CarriedCut| d.key == key) {
                return Err("each edit has a key of its own, up to 64 characters".into());
            }
            let recipe = c.recipe.checked()?;
            cuts.push(CarriedCut { key, recipe });
        }
        self.cuts = cuts;
        if let Some(k) = &self.current {
            if !self.cuts.iter().any(|c| &c.key == k) {
                return Err("the current version is none of the edits".into());
            }
        }
        Ok(self)
    }

    /// The edit that is the current version, when one is.
    pub fn current_cut(&self) -> Option<&CarriedCut> {
        let k = self.current.as_deref()?;
        self.cuts.iter().find(|c| c.key == k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(key: &str, start: f64) -> CarriedCut {
        CarriedCut {
            key: key.into(),
            recipe: CutRecipe {
                start: Some(start),
                ..Default::default()
            },
        }
    }

    #[test]
    fn a_carry_is_checked_before_a_server_keeps_it() {
        let c = Carry {
            description: "  a good round \n".into(),
            recorded_source: Some("desktop".into()),
            poster_time: Some(f64::NAN),
            collections: vec!["Best of".into(), "best of".into(), " Night ".into()],
            cuts: vec![cut("a", 2.0), cut("b", 4.0)],
            current: Some("b".into()),
            ..Default::default()
        }
        .checked()
        .unwrap();
        assert_eq!(c.description, "a good round");
        assert_eq!(c.recorded_source.as_deref(), Some("device"));
        assert_eq!(c.poster_time, None, "not a time");
        assert_eq!(c.collections, ["Best of", "Night"], "one of each, trimmed");
        assert_eq!(c.current_cut().map(|c| c.key.as_str()), Some("b"));
        let unknown = Carry {
            recorded_source: Some("guess".into()),
            ..Default::default()
        };
        assert_eq!(unknown.checked().unwrap().recorded_source, None);
        let twice = Carry {
            cuts: vec![cut("a", 2.0), cut("a", 3.0)],
            ..Default::default()
        };
        assert!(twice.checked().is_err(), "one key twice");
        let elsewhere = Carry {
            cuts: vec![cut("a", 2.0)],
            current: Some("z".into()),
            ..Default::default()
        };
        assert!(elsewhere.checked().is_err(), "current names no edit");
        let nothing = Carry {
            cuts: vec![CarriedCut {
                key: "a".into(),
                recipe: CutRecipe::default(),
            }],
            ..Default::default()
        };
        assert!(nothing.checked().is_err(), "an edit that changes nothing");
        let older: Carry = serde_json::from_str("{}").unwrap();
        assert_eq!(older, Carry::default());
    }
}
