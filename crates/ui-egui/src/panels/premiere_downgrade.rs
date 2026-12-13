//! File ▸ Downgrade Premiere Project: pick a project, choose the version, save the copy.
use crate::OpenEditorApp;
use crate::native_dialogs::FileDialog;
use crate::panels::command_forms::{self, Accepted, FormOwner};
use craft::ui::patterns::form_dialogs::{DialogFields, HostedParamDialog, Param, ParamDialog, ParamKind, ParamResult};
use serde_json::{Value, json};

const KEY: &str = "premiereDowngrade";

/// Asks for the project to downgrade; its version dialog follows.
pub fn open(app: &mut OpenEditorApp, ctx: &egui::Context) -> Result<Value, String> {
    let ctx = ctx.clone();
    app.pick_file_dialog(FileDialog::open_file("Premiere", &["prproj"]), move |app, paths| {
        let Some(path) = paths.into_iter().next() else { return Ok(Value::Null) };
        version_form(app, &ctx, path)
    })
}

fn version_form(app: &mut OpenEditorApp, ctx: &egui::Context, path: String) -> Result<Value, String> {
    let answer = app.session.execute("file.premiereProjectVersion", json!({ "path": path })).map_err(|e| e.to_string())?;
    let version = answer["version"].as_i64().unwrap_or(1);
    let form = HostedParamDialog::new(ctx, KEY, DialogFields::new(), move |_| {
        let caption = tlf!("Target version (the file has {version}):", version = version);
        let rows = vec![Param::new("target", caption, ParamKind::int(Some(1), Some(version), 1))];
        ParamDialog::new(KEY, tl!("Downgrade Premiere Project"), rows).ok_label(tl!("Save Copy…").into())
    });
    command_forms::open(app, ctx, form, Box::new(Owner { path }))
}

struct Owner {
    path: String,
}

impl FormOwner for Owner {
    fn accept(&mut self, app: &mut OpenEditorApp, _: &egui::Context, result: &ParamResult) -> Accepted {
        let target = result.fields.int("target").unwrap_or(1);
        let source = self.path.clone();
        let stem = std::path::Path::new(&source).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let dialog = FileDialog::save_as("Premiere", &["prproj"], &format!("{stem}-v{target}.prproj"));
        app.pick_ui_file_dialog(dialog, move |app, paths| {
            let Some(output) = paths.into_iter().next() else { return };
            let params = json!({ "path": source, "output": output, "target": target });
            match app.session.execute("file.downgradePremiereProject", params) {
                Ok(_) => app.ui.status = tlf!("Downgraded copy saved to {path}", path = output),
                Err(e) => app.ui.status = e.to_string(),
            }
        });
        Accepted::Close
    }
}
