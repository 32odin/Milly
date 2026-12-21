use super::trash::format_size;
use super::*;

pub(super) fn block(ctx: &Context) -> Vec<Block> {
    let Some(state) = &ctx.semantic else {
        return Vec::new();
    };
    let status = &state.status;
    let model = match &status.model {
        Some(model) => t_with(
            "settings.semantic.modelReady",
            &[
                ("name", &model.name),
                ("dimensions", &model.dimensions.to_string()),
                ("tokens", &model.tokens.to_string()),
                ("size", &format_size(model.bytes)),
            ],
        ),
        None => t_with(
            "settings.semantic.modelMissing",
            &[("path", &state.model_path.display().to_string())],
        ),
    };
    let index = match &status.index {
        Some(_) if state.mismatch => t("settings.semantic.indexMismatch"),
        Some(index) => t_with(
            "settings.semantic.indexReady",
            &[
                ("documents", &index.documents.to_string()),
                ("chunks", &index.chunks.to_string()),
                ("size", &format_size(index.bytes)),
                (
                    "memory",
                    &format_size(u64::try_from(index.memory_bytes).unwrap_or(u64::MAX)),
                ),
            ],
        ),
        None if status.model.is_some() => t("settings.semantic.indexMissing"),
        None => t("settings.semantic.indexNeedsModel"),
    };
    let mut rows = vec![
        info(
            t("settings.semantic.model"),
            Some(model),
            Control::Buttons(vec![
                Button::new(
                    t("settings.semantic.chooseModel"),
                    Action::SemanticChooseModel,
                )
                .icon(ButtonIcon::Folder)
                .enabled(!state.busy),
            ]),
        ),
        info(
            t("settings.semantic.index"),
            Some(index),
            Control::Buttons(vec![
                Button::new(t("settings.semantic.rebuild"), Action::SemanticRebuild)
                    .enabled(status.model.is_some() && ctx.workspace.is_some() && !state.busy),
                Button::new(t("settings.semantic.remove"), Action::SemanticRemoveIndex)
                    .enabled(status.index.is_some() && !state.busy),
            ]),
        ),
    ];
    if state.busy {
        rows.push(info(
            t("settings.semantic.busy"),
            Some(t("settings.semantic.busyHint")),
            Control::Status {
                text: t("settings.semantic.busyStatus"),
                tone: Tone::Secondary,
            },
        ));
    }
    if ctx.workspace.is_none() {
        rows.push(info(t("settings.semantic.noVault"), None, Control::Note));
    }
    rows.push(info(
        t("settings.semantic.local"),
        Some(t("settings.semantic.localHint")),
        Control::Note,
    ));
    vec![Block {
        title: t("settings.semantic.section"),
        rows,
    }]
}
