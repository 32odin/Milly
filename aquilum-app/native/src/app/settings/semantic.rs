use std::sync::Arc;

use masonry::app::RenderRoot;

use super::*;
use crate::app::SemanticTask;
use crate::app::book::Picked;
use crate::app::jobs;
use crate::ui::settings::schema::SemanticState;

impl App {
    pub(in crate::app) fn semantic_state(&self) -> SemanticState {
        let data = &self.workspace.data_dir;
        let model = aquilum_core::semantic::load_model(data).ok().flatten();
        let index = aquilum_core::semantic::load_index(data).ok().flatten();
        let mismatch = match (&model, &index) {
            (Some(model), Some(index)) => index.model != model.hash,
            _ => false,
        };
        SemanticState {
            status: aquilum_core::semantic::Status {
                model: model
                    .as_ref()
                    .map(|model| aquilum_core::semantic::model_info(model, data)),
                index: index
                    .as_ref()
                    .map(|index| aquilum_core::semantic::index_stats(index, data)),
            },
            model_path: aquilum_core::semantic::model_path(data),
            busy: self.semantic_job.is_some(),
            mismatch,
        }
    }

    fn semantic_done(task: Option<SemanticTask>, result: Result<(), String>) -> Picked {
        Picked::SemanticDone { task, result }
    }

    fn spawn_semantic_job(
        &mut self,
        task: SemanticTask,
        job: impl FnOnce() -> Result<(), String> + Send + 'static,
    ) {
        self.semantic_job = Some(task);
        let tx = self.picked_tx.clone();
        let wake = Arc::clone(&self.workspace.wake);
        let job = jobs::deliver("semantic index", tx, &wake, move || {
            let result = job();
            Some(Self::semantic_done(Some(task), result))
        });
        if job.is_none() {
            self.semantic_job = None;
            self.queue_fail(t("settings.semantic.startFailed"));
        }
        self.own(job);
    }

    pub(in crate::app) fn semantic_choose_model(&mut self) -> Effect {
        if self.semantic_job.is_some() {
            return Effect::None;
        }
        self.semantic_job = Some(SemanticTask::InstallModel);
        let data = self.workspace.data_dir.clone();
        let filter = t("settings.semantic.model");
        let job = jobs::deliver(
            "semantic model",
            self.picked_tx.clone(),
            &self.workspace.wake,
            move || {
                let Some(path) = crate::native_dialog::pick_file(&filter, &["json"]) else {
                    return Some(Self::semantic_done(None, Ok(())));
                };
                let result = aquilum_core::semantic::install_model(&data, &path).map(|_| ());
                Some(Self::semantic_done(
                    Some(SemanticTask::InstallModel),
                    result,
                ))
            },
        );
        if job.is_none() {
            self.semantic_job = None;
            self.queue_fail(t("settings.semantic.startFailed"));
        }
        self.own(job);
        Effect::Content
    }

    pub(in crate::app) fn semantic_rebuild_index(&mut self) -> Effect {
        if self.semantic_job.is_some() {
            return Effect::None;
        }
        let Some(workspace) = self.tree.root().map(Path::to_path_buf) else {
            self.queue_fail(t("settings.semantic.noVault"));
            return Effect::Content;
        };
        let data = self.workspace.data_dir.clone();
        self.spawn_semantic_job(SemanticTask::RebuildIndex, move || {
            let Some(model) = aquilum_core::semantic::load_model(&data)? else {
                return Err("semantic model is not installed".to_owned());
            };
            aquilum_core::semantic::rebuild_index(&data, &workspace, &model).map(|_| ())
        });
        Effect::Content
    }

    pub(in crate::app) fn semantic_remove_index(&mut self) -> Effect {
        if self.semantic_job.is_some() {
            return Effect::None;
        }
        let data = self.workspace.data_dir.clone();
        self.spawn_semantic_job(SemanticTask::RemoveIndex, move || {
            aquilum_core::semantic::remove_index(&data).map(|_| ())
        });
        Effect::Content
    }

    pub(in crate::app) fn finish_semantic_task(
        &mut self,
        root: &mut RenderRoot,
        task: Option<SemanticTask>,
        result: Result<(), String>,
    ) {
        self.semantic_job = None;
        if let Some(task) = task {
            match result {
                Ok(()) => {
                    let key = match task {
                        SemanticTask::InstallModel => "settings.semantic.modelInstalled",
                        SemanticTask::RebuildIndex => "settings.semantic.indexRebuilt",
                        SemanticTask::RemoveIndex => "settings.semantic.indexRemoved",
                    };
                    self.notify_info(root, t(key));
                }
                Err(error) => {
                    report!("semantic search: {error}");
                    self.fail(root, error);
                }
            }
        }
        self.refresh_section(root, Section::Data);
    }
}
