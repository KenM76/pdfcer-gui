# PROVENANCE — PaddleOCR PP-OCRv6 small models (English and French)

Three files that pdfcer-gui redistributes in its portable folder as
`models/paddle/`, where the PaddleOCR recogniser
(`pdfcer_core::ocr::engine_paddle`) loads them. They are not a Cargo dependency,
so `package-portable.py` copies this directory and the attribution is written
by hand in `about.hbs` and in the About dialog.

- **Creator:** the PaddleOCR authors (PaddlePaddle,
  <https://github.com/PaddlePaddle/PaddleOCR>), who trained PP-OCRv6 and
  published the ONNX exports.
- **Source:** Hugging Face:
  - `PaddlePaddle/PP-OCRv6_small_det_onnx` at commit
    `28fe5895c24fd108c19eb3e8479f4ab385fbfc62`, file `inference.onnx`;
  - `PaddlePaddle/PP-OCRv6_small_rec_onnx` at commit
    `b8f84f0b80c529de40b4fbb3544b84fa7233a513`, files `inference.onnx` and
    `inference.yml`.
- **Licence: `Apache-2.0`**, as both model cards declare. `LICENSE` in this
  directory is PaddleOCR's copy of the licence text.
- **Languages:** one multilingual recogniser with 18,708 dictionary entries.
  English and French are the ones pdfcer ships it for; every accent and
  ligature Québécois text uses (é è ê ë à â î ï ô û ù ü ÿ ç œ æ) is in the
  dictionary, with digits, punctuation and drafting signs such as ° ± Ø.

## Changes made by pdfcer (Apache-2.0 §4(b))

- `det.onnx`, `rec.onnx` — **unchanged**, renamed only.
- `dict.txt` — **extracted** from `inference.yml`, `PostProcess.character_dict`,
  one entry per line, LF endings, with `yaml.safe_load` so an entry YAML keeps
  (U+3000 ideographic space) is kept. The engine prefers `dict.txt` to the yml;
  its yml reader refuses that entry (engine request G346).

| Shipped as | Upstream | Bytes | SHA-256 |
|---|---|---:|---|
| `det.onnx` | `PP-OCRv6_small_det_onnx/inference.onnx` | 9,880,512 | `d73e0058b7a8086bbd57f3d10b8bcd4ff95363f67e06e2762b5e814fe9c9410e` |
| `rec.onnx` | `PP-OCRv6_small_rec_onnx/inference.onnx` | 21,159,378 | `5435fd747c9e0efe15a96d0b378d5bd157e9492ed8fd80edf08f30d02fa24634` |
| `dict.txt` | `PP-OCRv6_small_rec_onnx/inference.yml`, extracted | 74,947 | `b5f2bfe2bdd9448429e3e82b51c789775d9b42f2403d082b00662eb77e401c5d` |

## Why the small pair

Measured with the engine CLI against the PP-OCRv5 Latin mobile pair it
replaces, on `ncored-benchmark-cad-drawing.pdf` at 200 dpi: 318 words matching
the drawing's own text against 240, mean confidence 98.4 % against 90.0 %, 8 s
against 12 s. On `fixtures/ocr-two-columns.pdf` the text is identical. The
medium recogniser is 3.6 times larger for no gain on that fixture.

Shipping, and the choice of English and French over the engine's Chinese
models, are the operator's rulings.
