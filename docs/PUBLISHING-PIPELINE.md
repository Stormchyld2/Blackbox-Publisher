# Publishing Pipeline — design and acceptance criteria

```text
validate book.json + paths
  → resolve explicit manuscript section order
  → apply local CSS and owner-selected artwork
  → run Vivliostyle CLI with constrained arguments
  → inspect generated PDF and record diagnostics
  → save into selected exports directory
```

## Required workflows
- Export full-book PDF and selected chapter PDF.
- Add page-range extraction only after page indices are reliable.
- Support digital and print-oriented PDF settings; do not conflate successful rendering with print compliance.
- Separate cover and interior files where required by the destination marketplace/printer.

## Rendering proof
Test a representative multi-page book including title, chapter opener, odd/even interior pages, body text, stat block, callout, table, page numbers and original border artwork. The first prototype should use placeholder text in Git; owner-approved proprietary assets remain local.

## Publication preflight
Inspect PDF trim dimensions, bleed, margins/gutter, font embedding, images (effective resolution), page numbering, blank pages, overflows and missing assets. PDF/X, CMYK and vendor-specific compatibility are unverified until tested using suitable tooling and the service's current specifications.

## Security and process
All source paths must resolve inside an approved book root. Do not download remote fonts/images during an offline build. Do not let a book manifest choose arbitrary commands or execution arguments. Capture actionable errors without logging manuscript contents.

## Unverified dependencies
Vivliostyle CLI integration, the print export profile, font licensing, artwork quality, PDF inspection and Windows packaging have not yet been executed or verified.
