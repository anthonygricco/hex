//! Labs › Longer dictations: max duration picker on its Labs card.

use rune::{El, row, text};

use super::super::controls::{self, Paint};
use super::super::{Menu, Ui, general};
use crate::app_settings::LONG_DICTATION_MINUTES;
use crate::desktop::i18n::{tr, tr_fill};

pub(super) fn body(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> El {
    row()
        .key("long-dictation-row")
        .gap(8.0)
        .center_y()
        .flex_wrap()
        .child(
            text(tr("Max length"))
                .key("label")
                .font(controls::DESCRIPTION)
                .color(p.muted()),
        )
        .child(max_length_select(ui, p, layer))
}

fn max_length_select(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> El {
    let labels: Vec<String> = LONG_DICTATION_MINUTES
        .iter()
        .map(|minutes| tr_fill("{} min", &minutes.to_string()))
        .collect();
    let selected = LONG_DICTATION_MINUTES
        .iter()
        .position(|minutes| *minutes == ui.settings.labs.long_dictation_minutes)
        .unwrap_or(0);
    general::quiet_select(
        ui,
        p,
        Menu::Pick("long-dictation"),
        "long-dictation-minutes".to_owned(),
        tr("Max length"),
        labels,
        selected,
        |ui, index| {
            let minutes = LONG_DICTATION_MINUTES[index];
            ui.update(|settings| settings.labs.long_dictation_minutes = minutes);
        },
        layer,
    )
}
