---
name: translating-chinese-buddhist-fiction
description: Use when translating or reviewing long-form Chinese Buddhist fiction into American English, especially when a prior English manuscript, glossary, fixed Chinese personal names, cross-chapter continuity, or culture adaptation constraints must be preserved.
---

# Translating Chinese Buddhist Fiction

## Core rule

Produce natural American literary prose without changing facts, relationships, Buddhist meaning, emotional force, or narrative point of view. Adapt expression, not the world of the story.

## Before translating

1. Find the exact source boundary. Quote the last completed source sentence and the first untranslated sentence in working notes.
2. Read the glossary and obey it. Treat it as the terminology authority unless the user gives a newer correction.
3. Sample the prior English manuscript near the boundary and from two earlier scenes. Match its names, titles, capitalization, dialogue style, tense, and narrative distance.
4. Build a short continuity sheet for names, relationships, locations, recurring Buddhist terms, and current plot state. Do not emit it with the translation.

## Translate in bounded chunks

- Split only at chapter, scene, or paragraph boundaries. Keep enough preceding text for pronouns and scene continuity.
- Preserve every paragraph and its order. Never summarize, merge away details, add teaching, soften sexual or emotional content, or invent transitions.
- Preserve dialogue boundaries exactly: a source paragraph that opens with speech must open with an English quotation mark, and every spoken passage must close cleanly.
- Keep Chinese personal names in the established romanized form. Do not replace them with Western names or translate the meaning of a name.
- Use the glossary's Buddhist terms exactly. Where it is silent, prefer established English Buddhist usage and stay consistent.
- Convert Chinese syntax into idiomatic English. Recast idioms when needed, but retain their intent and strength.
- Translate an idiom for its function in the sentence, not its dictionary image. Keep its speaker, target, number, and emotional force clear in English.
- Adapt measurements, explanations, and social cues only when natural English phrasing is enough. Keep yuan, Chinese places, institutions, foods, kinship, history, and religious practice factually Chinese.
- Distinguish moral judgment from relationship language. For example, `情义` usually concerns loyalty, affection, or regard for a bond; do not flatten it to generic “decency” unless the context is plainly moral.
- Output only plain translated prose unless the user asks for notes. Do not wrap it in Markdown fences, add a label, or prefix it with commentary.

## Assemble by chapter

- Keep the final manuscript as one Markdown file per chapter under `translation/part-1/` or `translation/part-2/`. Use names such as `chapter-10-resolving-doubts-in-city-a.md`.
- Put one `#` chapter heading at the top, followed by the chapter prose. Do not add analysis, chunk IDs, review notes, or translator commentary to the reader-facing file.
- Chunks are work units, not final files. Assemble them in source order, check every join, and review the assembled chapter before marking it complete.
- If a chapter is partly translated already, copy its approved English opening unchanged and append the reviewed continuation in the same chapter file. Do not split one chapter across the legacy TXT and Markdown outputs.
- Keep source chunks, draft variants, continuity notes, and review reports under `.translation-work/`, outside the final `translation/` tree. Create a chapter work folder only when that chapter starts.
- Do not build a new all-in-one TXT file. A combined edition may be exported from the chapter files only after every chapter is approved.

## Check each chunk

Compare source and translation paragraph by paragraph:

- same paragraph count and order;
- all names, numbers, dates, dialogue turns, and concrete actions retained;
- glossary terms and recurring names match prior chapters;
- no Chinese source remains unintentionally;
- no new explanation, moral, or plot fact appears;
- American English reads smoothly without erasing the Chinese setting;
- quotation marks are paired, dialogue begins and ends cleanly, and no stray control or spacing characters remain;
- the first and last lines join cleanly to adjacent chunks.

If a phrase is uncertain, mark it for review outside the manuscript. Do not silently guess.

## Whole-book pass

After assembly, search for variant spellings and glossary violations, then review chapter joins, file and heading sequence, omissions, duplicated passages, and character continuity. Keep an audit copy with stable source chunk IDs outside the final chapter tree until final approval.
