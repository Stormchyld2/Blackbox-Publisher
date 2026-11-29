# Book Package Specification — draft v0

Each book is a declarative folder in a user-selected library, not an executable plugin.

```text
Books/
  player-handbook/
    book.json
    book.css
    manuscript/
      front-matter/
        01-title.md
        02-copyright.md
      chapters/
        01-introduction.md
      appendices/
      back-matter/
    artwork/
    exports/
```

Candidate `book.json` (not yet implemented):

```json
{
  "schemaVersion": 1,
  "id": "player-handbook",
  "title": "Blackbox Protocol Player Handbook",
  "theme": "blackbox-core",
  "sections": [
    { "path": "manuscript/front-matter/01-title.md", "type": "title" },
    { "path": "manuscript/chapters/01-introduction.md", "type": "chapter" }
  ],
  "css": "book.css"
}
```

Implementation rules:
- Validate schema version, identity and nonempty title.
- Detect duplicate book IDs across a library.
- Preserve explicit section order rather than deriving publication order from filenames.
- Resolve every path within the canonical selected book root, rejecting absolute paths, traversal and symlink escape.
- Never execute manifest-provided shell commands.
- Keep sources unchanged during export; output is derived.
- Book CSS overrides shared CSS; optional snippets are reviewable edits.
- Report invalid/missing paths instead of using fake runtime data.
- Refresh folder discovery to pick up additional book packages, with no new application code required.
