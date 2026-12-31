//! # `dialogs` — the OCR windows
//!
//! [`ocr`] is Recognise text, [`remove_ocr`] Remove OCR text and
//! [`ocr_models`] Manage OCR models. The first two run over the pages
//! [`page_scope`](pdfcer_gui_pagescope::page_scope) picks.

pub mod ocr;
mod ocr_model;
pub mod ocr_models;
mod ocr_phase;
mod ocr_reading;
pub mod remove_ocr;
