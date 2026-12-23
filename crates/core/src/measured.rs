//! The monitor models that the user has tested on this PC. Each has a file like those in `monitors/`, so it can be shared.

use crate::description::Description;
use crate::names::ModelId;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

pub struct MeasuredModels {
    folder: PathBuf,
}

impl MeasuredModels {
    /// `folder` is Toneflip's own.
    pub fn new(folder: &Path) -> MeasuredModels {
        MeasuredModels { folder: folder.join("monitors") }
    }

    fn file(&self, model: &ModelId) -> PathBuf {
        self.folder.join(format!("{}.toml", model.as_str()))
    }

    /// A file that can't be read counts as none. Then the model can be tested again.
    pub fn find(&self, model: &ModelId) -> Option<Description> {
        let text = fs::read_to_string(self.file(model)).ok()?;
        Description::parse(&text).ok().filter(|description| description.model == *model)
    }

    pub fn save(&self, description: &Description) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        fs::write(self.file(&description.model), text(description))
    }
}

/// What the window gets has other names and no codes, so both are changed here.
fn text(description: &Description) -> String {
    let mut file = Table::try_from(description).expect("a description fits into a file");
    for (old, new) in [("shortName", "short-name"), ("pictureMode", "picture-mode")] {
        if let Some(value) = file.remove(old) {
            file.insert(new.into(), value);
        }
    }
    let set = |place: &mut Value, name: &str, value: Value| {
        place.as_table_mut().expect("this part is a table").insert(name.into(), value);
    };
    if let Some(picture) = &description.picture_mode {
        set(&mut file["picture-mode"], "code", i64::from(picture.code.get()).into());
    }
    let places = file["settings"].as_array_mut().expect("the settings are a list");
    for (place, setting) in places.iter_mut().zip(&description.settings) {
        set(place, "code", i64::from(setting.code.get()).into());
        let disturbs: Vec<Value> = setting.disturbs.iter().map(|id| id.as_str().into()).collect();
        set(place, "disturbs", disturbs.into());
    }
    let content = toml::to_string_pretty(&file).expect("a table fits into a file");
    format!(
        "# Toneflip {} tested this model on its owner's PC. The file has no serial number in it.\n\
         # Share it with the Toneflip project if you want this model to get full support for everyone.\n\n\
         {content}",
        env!("CARGO_PKG_VERSION")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::{asus, lenovo};
    use crate::library;

    #[test]
    fn a_tested_model_is_there_again_after_a_restart() {
        let folder = std::env::temp_dir().join(format!("toneflip-measured-{}", std::process::id()));
        let models = MeasuredModels::new(&folder);
        let real = library::find(&ModelId::new("AUS1B5E").unwrap()).unwrap();
        for description in [real, asus(), lenovo()] {
            models.save(&description).unwrap();
            assert_eq!(models.find(&description.model), Some(description));
        }
        let model = ModelId::new("AUS1B5E").unwrap();
        fs::copy(models.file(&lenovo().model), models.file(&model)).unwrap();
        assert_eq!(models.find(&model), None, "the file is about another model");
        fs::write(models.file(&model), "model = ").unwrap();
        assert_eq!(models.find(&model), None);
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(models.find(&model), None);
        fs::write(&folder, "").unwrap();
        assert!(models.save(&asus()).is_err());
        fs::remove_file(folder).unwrap();
    }
}
