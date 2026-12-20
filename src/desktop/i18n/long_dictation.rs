//! Labs › Longer dictations: its Labs card and duration label.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Longer dictations", ["Dłuższe dyktowanie", "更长听写时长", "長時間の音声入力", "Längeres Diktieren", "Dictados más largos", "Довше диктування"]),
    ("Raise the 30-minute limit on a single dictation capture to 60, 90, or 120 minutes", ["Zwiększ 30-minutowy limit pojedynczego dyktowania do 60, 90 lub 120 minut", "将单次听写录制的 30 分钟上限提高至 60、90 或 120 分钟", "1回の音声入力の30分上限を60分、90分、または120分に引き上げます", "Erhöht das 30-Minuten-Limit einer einzelnen Diktataufnahme auf 60, 90 oder 120 Minuten", "Aumenta el límite de 30 minutos de una sola captura de dictado a 60, 90 o 120 minutos", "Збільшує 30-хвилинне обмеження одного запису диктування до 60, 90 або 120 хвилин"]),
    ("Max length", ["Maksymalny czas", "最长时长", "最大時間", "Maximale Dauer", "Duración máxima", "Макс. тривалість"]),
];

pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Longer dictations", "Dictées plus longues"),
    (
        "Raise the 30-minute limit on a single dictation capture to 60, 90, or 120 minutes",
        "Porte la limite de 30 minutes d'une seule dictée à 60, 90 ou 120 minutes",
    ),
    ("Max length", "Durée maximale"),
];

pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Longer dictations", "Ditados mais longos"),
    (
        "Raise the 30-minute limit on a single dictation capture to 60, 90, or 120 minutes",
        "Aumenta o limite de 30 minutos de uma única gravação de ditado para 60, 90 ou 120 minutos",
    ),
    ("Max length", "Duração máxima"),
];

pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Longer dictations", "Более длинная диктовка"),
    (
        "Raise the 30-minute limit on a single dictation capture to 60, 90, or 120 minutes",
        "Увеличивает 30-минутный лимит одной записи диктовки до 60, 90 или 120 минут",
    ),
    ("Max length", "Макс. длительность"),
];

pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Longer dictations", "Hosszabb diktálások"),
    (
        "Raise the 30-minute limit on a single dictation capture to 60, 90, or 120 minutes",
        "Megemeli az egyetlen diktálási felvétel 30 perces korlátját 60, 90 vagy 120 percre",
    ),
    ("Max length", "Max. hossz"),
];

pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Longer dictations", "Daha uzun dikteler"),
    (
        "Raise the 30-minute limit on a single dictation capture to 60, 90, or 120 minutes",
        "Tek bir dikte kaydının 30 dakikalık sınırını 60, 90 veya 120 dakikaya çıkarır",
    ),
    ("Max length", "Maks. süre"),
];
